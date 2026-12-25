//! Which program has the terminal.

use portable_pty::MasterPty;

#[cfg(target_os = "linux")]
pub fn command(terminal: &dyn MasterPty, shell: Option<u32>) -> Option<String> {
    let leader = u32::try_from(terminal.process_group_leader()?).ok()?;
    if Some(leader) == shell {
        return None;
    }
    let name = std::fs::read_to_string(format!("/proc/{leader}/comm")).ok()?;
    Some(name.trim_end().to_owned())
}

/// Windows has no such thing. What the shell has started and what is still running comes close.
#[cfg(windows)]
pub fn command(_: &dyn MasterPty, shell: Option<u32>) -> Option<String> {
    use windows::Win32::{
        Foundation::CloseHandle,
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
        },
    };
    /// It belongs to the terminal and not to what runs in there.
    const TERMINAL: &str = "conhost";
    let shell = shell?;
    let mut program = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut started = None;
    // SAFETY: the entry says how large it is, and the list is closed after its last use.
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut is_there = Process32FirstW(all, &mut program).is_ok();
        while is_there && started.is_none() {
            if program.th32ParentProcessID == shell {
                let name = String::from_utf16_lossy(&program.szExeFile);
                let name = name.trim_end_matches('\0');
                started = Some(crate::without_exe(name).to_owned()).filter(|name| name != TERMINAL);
            }
            is_there = Process32NextW(all, &mut program).is_ok();
        }
        let _ = CloseHandle(all);
    }
    started
}
