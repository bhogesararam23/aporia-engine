//! A Windows `AppContainer`: a process identity that can reach only what has been granted to it.
//!
//! An `AppContainer` is a token whose user is a *package SID* derived from a name, flagged as
//! low-box. Access checks against it need the ordinary DACL to allow **both** the user and the
//! container (and `ALL APPLICATION PACKAGES` counts for the container), so a file the user can read
//! but whose DACL does not name the package SID is closed to it, and so is every securable object
//! the user owns. Network access is a capability the token either carries or does not (`internetClient`),
//! and a container without it cannot reach any address, the host's loopback included.
//!
//! What this module does, and the order a host uses it in:
//!
//! 1. [`Container::create`] registers a profile and returns the package SID (as the string form too,
//!    which is what crosses a process boundary on a command line).
//! 2. [`grant`] adds an allow entry for that SID to the DACL of each path the view exposes, read-only
//!    or read-write, under a machine-wide lock (a DACL is read, changed and written back, and two
//!    hosts doing that to the same toolchain directory would lose one change). The returned
//!    [`Grant`] removes exactly that entry when it is dropped.
//! 3. [`run_contained`], in the *launcher* process, starts the command with that SID as its token's
//!    identity, only the launcher's three standard handles inherited, and waits for it. It is the
//!    launcher and not the host that creates the process because `std::process::Command` has no way to
//!    pass a security-capabilities attribute on stable Rust.
//!
//! What it does not do: it does not hide the *names* of files (a container can still be told a file
//! exists where the parent's DACL lets it traverse), it does not isolate the kernel, and it does not
//! restrict what an exposed path's own DACL already allowed `ALL APPLICATION PACKAGES` to do. The caller
//! measures the result from inside the container ([`is_app_container`]) and reports only that.

use std::ffi::{OsStr, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, FALSE, HANDLE, HLOCAL, LocalFree, TRUE,
    WAIT_FAILED, WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSidToSidW, EXPLICIT_ACCESS_W, GRANT_ACCESS,
    GetNamedSecurityInfoW, REVOKE_ACCESS, SE_FILE_OBJECT, SetEntriesInAclW, SetNamedSecurityInfoW,
    TRUSTEE_IS_SID, TRUSTEE_IS_UNKNOWN, TRUSTEE_W,
};
use windows_sys::Win32::Security::Isolation::{
    CreateAppContainerProfile, DeleteAppContainerProfile, DeriveAppContainerSidFromAppContainerName,
};
use windows_sys::Win32::Security::{
    ACL, CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION, FreeSid, GetTokenInformation,
    OBJECT_INHERIT_ACE, PSECURITY_DESCRIPTOR, PSID, SECURITY_CAPABILITIES, SID_AND_ATTRIBUTES,
    TOKEN_QUERY, TokenIsAppContainer, UNPROTECTED_DACL_SECURITY_INFORMATION,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_DELETE_CHILD, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, CreateProcessW, DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT,
    GetCurrentProcess, GetExitCodeProcess, INFINITE, InitializeProcThreadAttributeList,
    LPPROC_THREAD_ATTRIBUTE_LIST, OpenProcessToken, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
    PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, PROCESS_INFORMATION, ReleaseMutex,
    STARTF_USESTDHANDLES, STARTUPINFOEXW, UpdateProcThreadAttribute, WaitForSingleObject,
};

/// `S-1-15-3-1`: the capability that lets a container open outgoing connections.
const INTERNET_CLIENT: &str = "S-1-15-3-1";
/// `SE_GROUP_ENABLED`, the attribute a capability SID is given in a token.
const CAPABILITY_ENABLED: u32 = 0x0000_0004;

/// What an exposed path allows the container to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Read, list and execute.
    Read,
    /// Read, list, execute, create, change and delete.
    ReadWrite,
}

impl Access {
    fn mask(self) -> u32 {
        match self {
            Self::Read => FILE_GENERIC_READ | FILE_GENERIC_EXECUTE,
            Self::ReadWrite => {
                FILE_GENERIC_READ
                    | FILE_GENERIC_WRITE
                    | FILE_GENERIC_EXECUTE
                    | DELETE
                    | FILE_DELETE_CHILD
            }
        }
    }
}

fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(std::iter::once(0)).collect()
}

fn last_error(what: &str) -> String {
    format!("{what}: {}", std::io::Error::last_os_error())
}

fn hresult_text(what: &str, code: i32) -> String {
    format!("{what}: HRESULT {:#010x}", code as u32)
}

/// A SID converted from its string form, freed on drop.
struct Sid(PSID);

impl Sid {
    fn parse(text: &str) -> Result<Self, String> {
        let wide = wide(OsStr::new(text));
        let mut sid: PSID = null_mut();
        // SAFETY: `wide` is a NUL-terminated string that outlives the call, and `sid` is a live out
        // pointer; on success the system allocates the SID with `LocalAlloc`, which `Drop` frees.
        if unsafe { ConvertStringSidToSidW(wide.as_ptr(), &raw mut sid) } == FALSE {
            return Err(last_error(&format!("not a SID: `{text}`")));
        }
        Ok(Self(sid))
    }
}

impl Drop for Sid {
    fn drop(&mut self) {
        // SAFETY: allocated by `ConvertStringSidToSidW`, owned here, freed once.
        unsafe { LocalFree(self.0 as HLOCAL) };
    }
}

/// The text form of a SID the system returned (and still owns).
fn sid_text(sid: PSID) -> Result<String, String> {
    let mut text: *mut u16 = null_mut();
    // SAFETY: `sid` is a valid SID; `text` is a live out pointer, `LocalAlloc`ed by the system on success.
    if unsafe { ConvertSidToStringSidW(sid, &raw mut text) } == FALSE {
        return Err(last_error("cannot print the container SID"));
    }
    // SAFETY: on success `text` is a NUL-terminated UTF-16 string; its length is found by scanning to the NUL.
    let result = unsafe {
        let mut len = 0;
        while *text.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(text, len))
    };
    // SAFETY: allocated by the call above, freed once.
    unsafe { LocalFree(text as HLOCAL) };
    Ok(result)
}

/// A registered `AppContainer` profile. Dropping it deletes the profile.
#[derive(Debug)]
pub struct Container {
    name: Vec<u16>,
    sid: String,
}

impl Container {
    /// Register a profile called `name` (letters, digits, `.`, `-`, `_`; at most 64) and return it. A
    /// profile that already exists with this name is reused, which is what a crashed earlier run leaves.
    pub fn create(name: &str) -> Result<Self, String> {
        let wide_name = wide(OsStr::new(name));
        let display = wide(OsStr::new("aporia sandbox"));
        let mut sid: PSID = null_mut();
        // SAFETY: all strings are NUL-terminated and outlive the call; no capabilities are requested at
        // the profile (they are given per process); `sid` is a live out pointer.
        let result = unsafe {
            CreateAppContainerProfile(
                wide_name.as_ptr(),
                display.as_ptr(),
                display.as_ptr(),
                null(),
                0,
                &raw mut sid,
            )
        };
        if result == 0 {
            let text = sid_text(sid);
            // SAFETY: the SID came from `CreateAppContainerProfile`, which documents `FreeSid` for it.
            unsafe { FreeSid(sid) };
            return Ok(Self {
                name: wide_name,
                sid: text?,
            });
        }
        if result == hresult_from_win32(ERROR_ALREADY_EXISTS) {
            // SAFETY: as above, with the derive call, which documents `FreeSid` too.
            let derived = unsafe {
                DeriveAppContainerSidFromAppContainerName(wide_name.as_ptr(), &raw mut sid)
            };
            if derived != 0 {
                return Err(hresult_text("cannot derive the container SID", derived));
            }
            let text = sid_text(sid);
            // SAFETY: documented for the derived SID.
            unsafe { FreeSid(sid) };
            return Ok(Self {
                name: wide_name,
                sid: text?,
            });
        }
        Err(hresult_text(
            "cannot create the AppContainer profile",
            result,
        ))
    }

    /// The package SID, as `S-1-15-2-...`.
    #[must_use]
    pub fn sid(&self) -> &str {
        &self.sid
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        // SAFETY: the name is NUL-terminated; failing to delete a profile that is gone is harmless.
        unsafe { DeleteAppContainerProfile(self.name.as_ptr()) };
    }
}

fn hresult_from_win32(code: u32) -> i32 {
    ((code & 0xFFFF) | 0x8007_0000).cast_signed()
}

/// Held while a DACL is read, changed and written back. A named mutex, so that two processes (two
/// test binaries, two hosts) do not each read the old DACL and each write back without the other's entry.
struct AclLock(HANDLE);

impl AclLock {
    fn take() -> Result<Self, String> {
        let name = wide(OsStr::new("Local\\aporia-sandbox-acl"));
        // SAFETY: default security and a NUL-terminated name; the handle is closed in `Drop`.
        let handle = unsafe { CreateMutexW(null(), FALSE, name.as_ptr()) };
        if handle.is_null() {
            return Err(last_error("cannot create the ACL lock"));
        }
        // SAFETY: `handle` is the mutex just created.
        let waited = unsafe { WaitForSingleObject(handle, 60_000) };
        // 0x80 is WAIT_ABANDONED: the previous owner died holding it, and we own it now.
        if waited != WAIT_OBJECT_0 && waited != 0x80 {
            // SAFETY: closing the handle created above.
            unsafe { CloseHandle(handle) };
            return Err(if waited == WAIT_FAILED {
                last_error("cannot wait for the ACL lock")
            } else {
                "timed out waiting for another process to finish changing ACLs".to_string()
            });
        }
        Ok(Self(handle))
    }
}

impl Drop for AclLock {
    fn drop(&mut self) {
        // SAFETY: this thread owns the mutex (taken in `take`) and the handle is closed once.
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}

/// Rewrite `path`'s DACL with one entry for `sid` added (`GRANT_ACCESS`) or removed (`REVOKE_ACCESS`).
fn change_entry(
    path: &Path,
    sid: &Sid,
    mode: i32,
    mask: u32,
    is_directory: bool,
) -> Result<(), String> {
    let _lock = AclLock::take()?;
    let wide_path = wide(path.as_os_str());
    let mut old_dacl: *mut ACL = null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: `wide_path` is NUL-terminated; the out pointers are live; on success the DACL pointer
    // points into `descriptor`, which is `LocalAlloc`ed and freed below.
    let status = unsafe {
        GetNamedSecurityInfoW(
            wide_path.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &raw mut old_dacl,
            null_mut(),
            &raw mut descriptor,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!(
            "cannot read the ACL of {}: error {status}",
            path.display()
        ));
    }
    let entry = EXPLICIT_ACCESS_W {
        grfAccessPermissions: mask,
        grfAccessMode: mode,
        grfInheritance: if is_directory {
            CONTAINER_INHERIT_ACE | OBJECT_INHERIT_ACE
        } else {
            0
        },
        Trustee: TRUSTEE_W {
            pMultipleTrustee: null_mut(),
            MultipleTrusteeOperation: 0,
            TrusteeForm: TRUSTEE_IS_SID,
            TrusteeType: TRUSTEE_IS_UNKNOWN,
            ptstrName: sid.0.cast(),
        },
    };
    let mut new_dacl: *mut ACL = null_mut();
    // SAFETY: one entry whose trustee points at a live SID; `old_dacl` is valid (or null, which means
    // an empty DACL to start from); `new_dacl` is a live out pointer, `LocalAlloc`ed on success.
    let status = unsafe { SetEntriesInAclW(1, &raw const entry, old_dacl, &raw mut new_dacl) };
    let result = if status == ERROR_SUCCESS {
        // SAFETY: `wide_path` is NUL-terminated and `new_dacl` is the valid ACL just built. Marking
        // the DACL unprotected lets the change inherit down to children that inherit.
        let set = unsafe {
            SetNamedSecurityInfoW(
                wide_path.as_ptr().cast_mut(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION | UNPROTECTED_DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                new_dacl,
                null_mut(),
            )
        };
        if set == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!(
                "cannot write the ACL of {}: error {set}",
                path.display()
            ))
        }
    } else {
        Err(format!(
            "cannot build the ACL of {}: error {status}",
            path.display()
        ))
    };
    // SAFETY: both were allocated by the calls above and are freed once.
    unsafe {
        if !new_dacl.is_null() {
            LocalFree(new_dacl as HLOCAL);
        }
        LocalFree(descriptor as HLOCAL);
    }
    result
}

/// One path exposed to one container; the entry is removed when this is dropped.
#[derive(Debug)]
pub struct Grant {
    path: std::path::PathBuf,
    sid: String,
    is_directory: bool,
}

/// Remove the entry for the container named by `sid` from `path`'s DACL. This is what a [`Grant`]
/// does when it is dropped, for a grant whose host died before it could: the entry names a package SID
/// that no longer has a profile.
///
/// # Errors
/// The Windows error text when the SID or the ACL cannot be used.
pub fn revoke(path: &Path, sid: &str) -> Result<(), String> {
    let parsed = Sid::parse(sid)?;
    change_entry(path, &parsed, REVOKE_ACCESS, 0, path.is_dir())
}

/// Delete the profile called `name`, if there is one. Deleting one that is gone is not an error.
pub fn delete_profile(name: &str) {
    let wide_name = wide(OsStr::new(name));
    // SAFETY: the name is NUL-terminated; failing to delete a profile that is gone is harmless.
    unsafe { DeleteAppContainerProfile(wide_name.as_ptr()) };
}

/// Whether a process with this id is running now. An id that cannot be opened for query is treated as
/// running, because the cautious answer to "may I clean up after it?" is no.
#[must_use]
pub fn process_is_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::STILL_ACTIVE;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    // SAFETY: a plain query open; a null handle means the process is gone or closed to us.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid) };
    if handle.is_null() {
        // Access denied means it exists; invalid parameter means it does not.
        return std::io::Error::last_os_error().raw_os_error()
            != Some(
                i32::try_from(windows_sys::Win32::Foundation::ERROR_INVALID_PARAMETER)
                    .unwrap_or(87),
            );
    }
    let mut code = 0_u32;
    // SAFETY: `handle` is open; `code` is a live out value.
    let ok = unsafe { GetExitCodeProcess(handle, &raw mut code) };
    // SAFETY: closed once.
    unsafe { CloseHandle(handle) };
    ok == FALSE || code == STILL_ACTIVE.cast_unsigned()
}

/// Allow the container named by `sid` to use `path` as `access` says.
pub fn grant(path: &Path, sid: &str, access: Access) -> Result<Grant, String> {
    let is_directory = path.is_dir();
    let parsed = Sid::parse(sid)?;
    change_entry(path, &parsed, GRANT_ACCESS, access.mask(), is_directory)?;
    Ok(Grant {
        path: path.to_path_buf(),
        sid: sid.to_string(),
        is_directory,
    })
}

impl Drop for Grant {
    fn drop(&mut self) {
        if let Ok(sid) = Sid::parse(&self.sid) {
            // Best effort: a path deleted in the meantime has nothing to revoke.
            let _ = change_entry(&self.path, &sid, REVOKE_ACCESS, 0, self.is_directory);
        }
    }
}

/// Make a file handle inheritable, so that a child started with `bInheritHandles` would receive it.
/// The sandbox does this on purpose to a handle it then checks the contained command does *not* get.
///
/// # Errors
/// The Windows error text when the handle's flags cannot be changed.
pub fn make_inheritable(file: &std::fs::File) -> Result<(), String> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};
    // SAFETY: the handle belongs to `file`, which the caller holds for the duration of the call.
    let done = unsafe {
        SetHandleInformation(
            file.as_raw_handle(),
            HANDLE_FLAG_INHERIT,
            HANDLE_FLAG_INHERIT,
        )
    };
    if done == 0 {
        return Err(format!(
            "SetHandleInformation failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

/// Try to read `length` bytes through a handle *value* the caller was told about, without closing it.
/// This is how the sandbox checks that a handle its host left inheritable did not reach a contained
/// command: a value that is not a handle in this process reads nothing.
#[must_use]
pub fn read_handle_value(value: usize, length: usize) -> Option<Vec<u8>> {
    use std::io::Read;
    use std::mem::ManuallyDrop;
    use std::os::windows::io::FromRawHandle;
    // SAFETY: the wrapper is never dropped, so whatever the value names is not closed; reading from
    // a value that is not a file handle fails or returns bytes the caller compares with a marker.
    let mut file =
        ManuallyDrop::new(unsafe { std::fs::File::from_raw_handle(value as *mut c_void) });
    let mut bytes = vec![0_u8; length];
    file.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

/// Whether the current process runs in an `AppContainer`, as its own token says.
#[must_use]
pub fn is_app_container() -> bool {
    let mut token: HANDLE = null_mut();
    // SAFETY: the current process pseudo-handle is always valid; `token` is a live out pointer.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) } == FALSE {
        return false;
    }
    let mut flag: u32 = 0;
    let mut returned: u32 = 0;
    // SAFETY: `flag` is a live u32 and the size passed is its own; `token` is the handle just opened.
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenIsAppContainer,
            (&raw mut flag).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
            &raw mut returned,
        )
    };
    // SAFETY: closing the token opened above.
    unsafe { CloseHandle(token) };
    ok != FALSE && flag == 1
}

/// Quote one argument for a Windows command line so that the C runtime's parser (which `rustc`,
/// `cargo`, `node` and `python` all use) reads it back as the same string.
#[must_use]
pub fn quote_argument(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '\n', '\u{b}', '"']) {
        return arg.to_string();
    }
    let mut out = String::from("\"");
    let mut backslashes = 0_usize;
    for ch in arg.chars() {
        match ch {
            '\\' => backslashes += 1,
            '"' => {
                out.extend(std::iter::repeat_n('\\', backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            }
            _ => {
                out.extend(std::iter::repeat_n('\\', backslashes));
                out.push(ch);
                backslashes = 0;
            }
        }
    }
    out.extend(std::iter::repeat_n('\\', backslashes * 2));
    out.push('"');
    out
}

/// Start `command_line` in the container named by `sid`, with its working directory `cwd`, the
/// launcher's own environment, **only** the launcher's three standard handles inherited, and the
/// `internetClient` capability when `network` is true. Wait for it and return its exit code.
#[allow(clippy::too_many_lines)] // one linear sequence: identity, handles, attributes, start, wait
pub fn run_contained(
    command_line: &str,
    cwd: &Path,
    sid: &str,
    network: bool,
) -> Result<u32, String> {
    use std::os::windows::io::AsRawHandle;
    let container = Sid::parse(sid)?;
    let internet = Sid::parse(INTERNET_CLIENT)?;
    let mut capabilities = [SID_AND_ATTRIBUTES {
        Sid: internet.0,
        Attributes: CAPABILITY_ENABLED,
    }];
    let security = SECURITY_CAPABILITIES {
        AppContainerSid: container.0,
        Capabilities: if network {
            capabilities.as_mut_ptr()
        } else {
            null_mut()
        },
        CapabilityCount: u32::from(network),
        Reserved: 0,
    };
    let stdin = std::io::stdin().as_raw_handle();
    let stdout = std::io::stdout().as_raw_handle();
    let stderr = std::io::stderr().as_raw_handle();
    let mut inherited: Vec<HANDLE> = Vec::new();
    for handle in [stdin, stdout, stderr] {
        if !handle.is_null() && !inherited.contains(&handle) {
            inherited.push(handle);
        }
    }
    // The attribute list: how big, then build it.
    let mut size = 0_usize;
    // SAFETY: the documented sizing call: a null list and a live size out pointer; it reports
    // ERROR_INSUFFICIENT_BUFFER and sets `size`.
    unsafe { InitializeProcThreadAttributeList(null_mut(), 2, 0, &raw mut size) };
    let mut storage = vec![0_u8; size];
    let list: LPPROC_THREAD_ATTRIBUTE_LIST = storage.as_mut_ptr().cast();
    // SAFETY: `storage` is `size` bytes, as the sizing call asked.
    if unsafe { InitializeProcThreadAttributeList(list, 2, 0, &raw mut size) } == FALSE {
        return Err(last_error("cannot build the attribute list"));
    }
    let attributes = (|| {
        // SAFETY: `list` is initialised for two attributes; `security` outlives the call to
        // `CreateProcessW` below, which is when the value is read.
        if unsafe {
            UpdateProcThreadAttribute(
                list,
                0,
                PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES as usize,
                (&raw const security).cast(),
                std::mem::size_of::<SECURITY_CAPABILITIES>(),
                null_mut(),
                null(),
            )
        } == FALSE
        {
            return Err(last_error("cannot set the container identity"));
        }
        // SAFETY: as above; `inherited` outlives the call to `CreateProcessW`.
        if unsafe {
            UpdateProcThreadAttribute(
                list,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                inherited.as_ptr().cast(),
                inherited.len() * std::mem::size_of::<HANDLE>(),
                null_mut(),
                null(),
            )
        } == FALSE
        {
            return Err(last_error("cannot restrict the inherited handles"));
        }
        Ok(())
    })();
    if let Err(error) = attributes {
        // SAFETY: the list was initialised above.
        unsafe { DeleteProcThreadAttributeList(list) };
        return Err(error);
    }
    // SAFETY: a zeroed STARTUPINFOEXW is valid (plain integers and null pointers); the fields the
    // call reads are set next.
    let mut startup: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
    startup.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    startup.StartupInfo.hStdInput = stdin;
    startup.StartupInfo.hStdOutput = stdout;
    startup.StartupInfo.hStdError = stderr;
    startup.lpAttributeList = list;
    let mut line = wide(OsStr::new(command_line));
    let directory = wide(cwd.as_os_str());
    // SAFETY: a zeroed PROCESS_INFORMATION is valid and is filled by the call.
    let mut info: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: `line` is a mutable NUL-terminated buffer (the call may edit it), `directory` is
    // NUL-terminated, `startup` is a live STARTUPINFOEXW with its size set and its attribute list
    // initialised, and `info` is a live out struct. Environment null: the launcher's own.
    let created = unsafe {
        CreateProcessW(
            null(),
            line.as_mut_ptr(),
            null(),
            null(),
            TRUE,
            EXTENDED_STARTUPINFO_PRESENT,
            null(),
            directory.as_ptr(),
            &raw const startup.StartupInfo,
            &raw mut info,
        )
    };
    let create_error = (created == FALSE).then(|| last_error("cannot start the command"));
    // SAFETY: the list was initialised above and is no longer needed.
    unsafe { DeleteProcThreadAttributeList(list) };
    if let Some(error) = create_error {
        return Err(error);
    }
    // SAFETY: `info` holds the handles `CreateProcessW` returned; each is closed once.
    let code = unsafe {
        CloseHandle(info.hThread);
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1_u32;
        GetExitCodeProcess(info.hProcess, &raw mut code);
        CloseHandle(info.hProcess);
        code
    };
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::quote_argument;

    #[test]
    fn arguments_are_quoted_the_way_the_c_runtime_reads_them_back() {
        assert_eq!(quote_argument("plain"), "plain");
        assert_eq!(quote_argument(""), "\"\"");
        assert_eq!(quote_argument("two words"), "\"two words\"");
        assert_eq!(quote_argument("say \"hi\""), "\"say \\\"hi\\\"\"");
        assert_eq!(
            quote_argument("C:\\dir with space\\"),
            "\"C:\\dir with space\\\\\""
        );
        assert_eq!(quote_argument("a\\\"b"), "\"a\\\\\\\"b\"");
    }
}
