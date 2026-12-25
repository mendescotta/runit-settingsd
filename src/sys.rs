// SPDX-License-Identifier: LGPL-2.1-or-later
//! The one kernel call without a safe interface.
#![expect(unsafe_code, reason = "adjtimex has no safe wrapper")]

/// Whether the kernel considers the clock synchronized.
pub(crate) fn is_clock_synchronized() -> bool {
    // SAFETY: timex holds only integers, for which zero is valid.
    let mut state: libc::timex = unsafe { std::mem::zeroed() };
    // SAFETY: `state` is a valid timex; its zero `modes` means "read only".
    let status = unsafe { libc::adjtimex(&raw mut state) };
    status >= 0 && status != libc::TIME_ERROR && state.status & libc::STA_UNSYNC == 0
}
