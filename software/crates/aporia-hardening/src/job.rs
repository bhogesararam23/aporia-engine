//! A Windows job object: one process tree, ended together and bounded together.
//!
//! A job is the one Windows primitive that does what a PID namespace and a cgroup do on Linux for a
//! tree of processes. Assigning the command to a job (before it has run a single instruction, so no
//! descendant can be missed) gives:
//!
//! * **teardown**: `KILL_ON_JOB_CLOSE`, so when the host drops the job, whatever the command left
//!   behind is terminated, including a worker it detached into a console or process group of its own;
//! * **no escape**: `BREAKAWAY_OK` is not set, so `CREATE_BREAKAWAY_FROM_JOB` fails for the command;
//! * **tree limits**: committed memory and active-process count for the whole job, and CPU time summed
//!   over it (a limit Linux's cgroups cannot give);
//! * **UI limits**: no clipboard, no desktop switching, no system-parameter changes, no global atoms,
//!   no logoff.
//!
//! What it does not do is isolate: a job says nothing about which files or which network the tree
//! may use. That needs `AppContainer` or a restricted token, which are not implemented, and a Windows
//! run is therefore **degraded** in the filesystem and the network, with the report saying so; the job
//! is reported separately, from what [`Job::readback`] read back from the kernel.

use windows_sys::Win32::Foundation::{CloseHandle, FALSE, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
    JOB_OBJECT_LIMIT_JOB_MEMORY, JOB_OBJECT_LIMIT_JOB_TIME, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_UILIMIT_DESKTOP, JOB_OBJECT_UILIMIT_DISPLAYSETTINGS, JOB_OBJECT_UILIMIT_EXITWINDOWS,
    JOB_OBJECT_UILIMIT_GLOBALATOMS, JOB_OBJECT_UILIMIT_READCLIPBOARD,
    JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS, JOB_OBJECT_UILIMIT_WRITECLIPBOARD,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_BASIC_UI_RESTRICTIONS,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicAccountingInformation,
    JobObjectBasicUIRestrictions, JobObjectExtendedLimitInformation, QueryInformationJobObject,
    SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

/// What the job is to bound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JobLimits {
    /// Committed bytes for the whole tree.
    pub memory_bytes: Option<u64>,
    /// Processes alive at once in the tree.
    pub active_processes: Option<u32>,
    /// User-mode CPU seconds summed over the tree.
    pub cpu_seconds: Option<u64>,
}

/// What the kernel says about the job, read back after it was configured and again after the command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JobReadback {
    pub kill_on_close: bool,
    pub breakaway_allowed: bool,
    pub memory_limit: u64,
    pub active_process_limit: u32,
    pub cpu_limit_seconds: u64,
    pub ui_restrictions: u32,
    pub peak_memory: u64,
    pub total_processes: u32,
    pub active_processes: u32,
    pub terminated_processes: u32,
}

/// A job object owned by this process; closing it ends everything still in it.
#[derive(Debug)]
pub struct Job(HANDLE);

// SAFETY: a job handle is a kernel object reference with no thread affinity.
unsafe impl Send for Job {}
// SAFETY: every method takes `&self` and only passes the handle to thread-safe kernel calls.
unsafe impl Sync for Job {}

const UI_LIMITS: u32 = JOB_OBJECT_UILIMIT_DESKTOP
    | JOB_OBJECT_UILIMIT_DISPLAYSETTINGS
    | JOB_OBJECT_UILIMIT_EXITWINDOWS
    | JOB_OBJECT_UILIMIT_GLOBALATOMS
    | JOB_OBJECT_UILIMIT_READCLIPBOARD
    | JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS
    | JOB_OBJECT_UILIMIT_WRITECLIPBOARD;

fn last_error(what: &str) -> String {
    format!("{what}: {}", std::io::Error::last_os_error())
}

impl Job {
    /// Create a job with `limits`, kill-on-close, no breakaway and the UI restrictions.
    pub fn create(limits: &JobLimits) -> Result<Self, String> {
        // SAFETY: null attributes and a null name make an anonymous job with default security.
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return Err(last_error("CreateJobObjectW"));
        }
        let job = Self(handle);
        // SAFETY: an all-zero JOBOBJECT_EXTENDED_LIMIT_INFORMATION is a valid value (plain integers).
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        let mut flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if let Some(bytes) = limits.memory_bytes {
            flags |= JOB_OBJECT_LIMIT_JOB_MEMORY;
            info.JobMemoryLimit = usize::try_from(bytes).unwrap_or(usize::MAX);
        }
        if let Some(count) = limits.active_processes {
            flags |= JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
            info.BasicLimitInformation.ActiveProcessLimit = count;
        }
        if let Some(seconds) = limits.cpu_seconds {
            flags |= JOB_OBJECT_LIMIT_JOB_TIME;
            // 100-nanosecond units.
            info.BasicLimitInformation.PerJobUserTimeLimit =
                i64::try_from(seconds.saturating_mul(10_000_000)).unwrap_or(i64::MAX);
        }
        info.BasicLimitInformation.LimitFlags = flags;
        // SAFETY: `info` is a live, initialised struct of exactly the size passed, for the class named.
        let set = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                std::ptr::addr_of!(info).cast(),
                size_u32::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(),
            )
        };
        if set == FALSE {
            return Err(last_error("SetInformationJobObject (limits)"));
        }
        let ui = JOBOBJECT_BASIC_UI_RESTRICTIONS {
            UIRestrictionsClass: UI_LIMITS,
        };
        // SAFETY: as above, for the UI-restrictions class.
        let set = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectBasicUIRestrictions,
                std::ptr::addr_of!(ui).cast(),
                size_u32::<JOBOBJECT_BASIC_UI_RESTRICTIONS>(),
            )
        };
        if set == FALSE {
            return Err(last_error("SetInformationJobObject (UI restrictions)"));
        }
        Ok(job)
    }

    /// Put a process (by handle) in the job. It must not have started running yet, or a child it
    /// already made is outside.
    fn assign(&self, process: HANDLE) -> Result<(), String> {
        // SAFETY: both handles are valid for the call; the kernel only reads them.
        if unsafe { AssignProcessToJobObject(self.0, process) } == FALSE {
            return Err(last_error("AssignProcessToJobObject"));
        }
        Ok(())
    }

    /// Put a child `std` started with `CREATE_SUSPENDED` in the job, then let it run. The job is
    /// assigned while the process has executed nothing, so no descendant can be outside it.
    pub fn assign_and_resume(&self, child: &std::process::Child) -> Result<(), String> {
        use std::os::windows::io::AsRawHandle;
        self.assign(child.as_raw_handle())?;
        resume_process(child.id())
    }

    /// End every process in the job now, and reap nothing: the caller still waits for its child.
    pub fn terminate(&self) {
        // SAFETY: the handle is valid for the life of `self`; the exit code is arbitrary.
        unsafe { TerminateJobObject(self.0, 1) };
    }

    /// Whether the kernel says `child` is in this job.
    pub fn contains(&self, child: &std::process::Child) -> bool {
        use std::os::windows::io::AsRawHandle;
        let process: HANDLE = child.as_raw_handle();
        let mut result = FALSE;
        // SAFETY: `result` is a live BOOL; both handles are valid for the call.
        let ok = unsafe { IsProcessInJob(process, self.0, &raw mut result) };
        ok != FALSE && result != FALSE
    }

    /// What the kernel reports for the job now.
    pub fn readback(&self) -> JobReadback {
        let mut back = JobReadback::default();
        // SAFETY: zeroed plain-integer structs, then filled by the kernel up to the size passed.
        let mut ext: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: `ext` is live and the size is its own.
        let ok = unsafe {
            QueryInformationJobObject(
                self.0,
                JobObjectExtendedLimitInformation,
                std::ptr::addr_of_mut!(ext).cast(),
                size_u32::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(),
                std::ptr::null_mut(),
            )
        };
        if ok != FALSE {
            let flags = ext.BasicLimitInformation.LimitFlags;
            back.kill_on_close = flags & JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE != 0;
            back.breakaway_allowed =
                flags & windows_sys::Win32::System::JobObjects::JOB_OBJECT_LIMIT_BREAKAWAY_OK != 0;
            if flags & JOB_OBJECT_LIMIT_JOB_MEMORY != 0 {
                back.memory_limit = ext.JobMemoryLimit as u64;
            }
            if flags & JOB_OBJECT_LIMIT_ACTIVE_PROCESS != 0 {
                back.active_process_limit = ext.BasicLimitInformation.ActiveProcessLimit;
            }
            if flags & JOB_OBJECT_LIMIT_JOB_TIME != 0 {
                back.cpu_limit_seconds =
                    (ext.BasicLimitInformation.PerJobUserTimeLimit / 10_000_000) as u64;
            }
            back.peak_memory = ext.PeakJobMemoryUsed as u64;
        }
        let mut ui = JOBOBJECT_BASIC_UI_RESTRICTIONS {
            UIRestrictionsClass: 0,
        };
        // SAFETY: `ui` is live and the size is its own.
        let ok = unsafe {
            QueryInformationJobObject(
                self.0,
                JobObjectBasicUIRestrictions,
                std::ptr::addr_of_mut!(ui).cast(),
                size_u32::<JOBOBJECT_BASIC_UI_RESTRICTIONS>(),
                std::ptr::null_mut(),
            )
        };
        if ok != FALSE {
            back.ui_restrictions = ui.UIRestrictionsClass;
        }
        // SAFETY: a zeroed plain-integer struct.
        let mut accounting: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: `accounting` is live and the size is its own.
        let ok = unsafe {
            QueryInformationJobObject(
                self.0,
                JobObjectBasicAccountingInformation,
                std::ptr::addr_of_mut!(accounting).cast(),
                size_u32::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>(),
                std::ptr::null_mut(),
            )
        };
        if ok != FALSE {
            back.total_processes = accounting.TotalProcesses;
            back.active_processes = accounting.ActiveProcesses;
            back.terminated_processes = accounting.TotalTerminatedProcesses;
        }
        back
    }
}

fn size_u32<T>() -> u32 {
    u32::try_from(std::mem::size_of::<T>()).unwrap_or(u32::MAX)
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: the handle is owned by this value and closed once. With KILL_ON_JOB_CLOSE this
        // terminates every process still in the job.
        unsafe { CloseHandle(self.0) };
    }
}

/// Resume the one thread of a process that was created suspended. `std` gives the process handle but
/// not the thread's, so the thread is found by walking the system's thread snapshot for `pid`.
pub fn resume_process(pid: u32) -> Result<(), String> {
    // SAFETY: a snapshot of all threads; the handle is closed below.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(last_error("CreateToolhelp32Snapshot"));
    }
    // SAFETY: a zeroed plain-integer struct whose size field is set before use, as the API requires.
    let mut entry: THREADENTRY32 = unsafe { std::mem::zeroed() };
    entry.dwSize = size_u32::<THREADENTRY32>();
    let mut resumed = 0_u32;
    // SAFETY: `snapshot` is valid and `entry` is a live THREADENTRY32 with its size set.
    let mut more = unsafe { Thread32First(snapshot, &raw mut entry) } != FALSE;
    while more {
        if entry.th32OwnerProcessID == pid {
            // SAFETY: opens the thread by id with only the right to suspend and resume it.
            let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, FALSE, entry.th32ThreadID) };
            if !thread.is_null() {
                // SAFETY: `thread` is a valid handle with the right just requested.
                if unsafe { ResumeThread(thread) } != u32::MAX {
                    resumed += 1;
                }
                // SAFETY: `thread` is owned here and closed once.
                unsafe { CloseHandle(thread) };
            }
        }
        // SAFETY: as for Thread32First.
        more = unsafe { Thread32Next(snapshot, &raw mut entry) } != FALSE;
    }
    // SAFETY: `snapshot` is owned here and closed once.
    unsafe { CloseHandle(snapshot) };
    if resumed == 0 {
        return Err(format!("no thread of process {pid} could be resumed"));
    }
    Ok(())
}
