//! How a page hands over a text, and gets one back.
//!
//! 1. `aporia_room(n)` gives room for `n` bytes, and the page writes its question there.
//! 2. `aporia_ask(room, n)` takes the room back, and gives the place of the answer: four bytes with its length, the
//!    lowest first, and then the answer.
//! 3. `aporia_done(place)` gives the answer back when it was read.

/// The bytes in front of an answer that say how long it is.
const LENGTH: usize = 4;

fn give(bytes: Vec<u8>) -> *mut u8 {
    Box::into_raw(bytes.into_boxed_slice()).cast::<u8>()
}

/// # Safety
/// `at` has to come from [`give`] with so many bytes, and must not be used again.
unsafe fn take(at: *mut u8, length: usize) -> Vec<u8> {
    // SAFETY: by the caller, this is the box that `give` let go of.
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, length)) }.into_vec()
}

#[unsafe(no_mangle)]
pub extern "C" fn aporia_room(length: usize) -> *mut u8 {
    give(vec![0; length])
}

/// # Safety
/// `at` has to come from [`aporia_room`] with the same `length`, and must not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aporia_ask(at: *mut u8, length: usize) -> *mut u8 {
    // SAFETY: by the caller.
    let question = unsafe { take(at, length) };
    let answer = crate::ask(&String::from_utf8_lossy(&question));
    let size = u32::try_from(answer.len()).unwrap_or(u32::MAX);
    let mut out = Vec::with_capacity(LENGTH + answer.len());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(answer.as_bytes());
    give(out)
}

/// # Safety
/// `at` has to come from [`aporia_ask`], and must not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aporia_done(at: *mut u8) {
    let mut size = [0; LENGTH];
    // SAFETY: by the caller there are at least four bytes, and they say how many follow.
    unsafe { std::ptr::copy_nonoverlapping(at, size.as_mut_ptr(), LENGTH) };
    let length = LENGTH + u32::from_le_bytes(size) as usize;
    // SAFETY: by the caller, and this is the length that `aporia_ask` gave it.
    drop(unsafe { take(at, length) });
}

#[cfg(test)]
mod tests {
    use super::{LENGTH, aporia_ask, aporia_done, aporia_room};

    #[test]
    fn a_question_goes_in_and_an_answer_comes_out() {
        for question in ["{\"ask\":\"version\"}", "", "{", "\u{3b8}"] {
            let room = aporia_room(question.len());
            // SAFETY: the room has as many bytes as the question, is given back once, and the answer is read
            // within its length and given back once.
            let answer = unsafe {
                std::ptr::copy_nonoverlapping(question.as_ptr(), room, question.len());
                let at = aporia_ask(room, question.len());
                let mut size = [0; LENGTH];
                std::ptr::copy_nonoverlapping(at, size.as_mut_ptr(), LENGTH);
                let length = u32::from_le_bytes(size) as usize;
                let answer = std::slice::from_raw_parts(at.add(LENGTH), length).to_vec();
                aporia_done(at);
                answer
            };
            let answer = String::from_utf8(answer).unwrap();
            assert_eq!(answer, crate::ask(question));
        }
    }
}
