//! The system's own terminal, for "Open in Terminal".

use super::native;
use std::{os::windows::process::CommandExt, path::Path, process::Command};

/// Windows Terminal comes first, which Windows 11 has. `{}` stands for the folder.
const TERMINALS: [(&str, &[&str]); 4] =
    [("wt.exe", &["-d", "{}"]), ("pwsh.exe", &["-NoLogo"]), ("powershell.exe", &["-NoLogo"]), ("cmd.exe", &[])];
/// A window of their own, even if this app has a console.
const CREATE_NEW_CONSOLE: u32 = 0x10;

pub fn open_terminal(folder: &Path) {
    let folder = native(folder);
    let is_started = TERMINALS.iter().any(|(program, arguments)| {
        let arguments = arguments.iter().map(|argument| argument.replace("{}", &folder.to_string_lossy()));
        let mut command = Command::new(program);
        command.args(arguments).current_dir(&folder).creation_flags(CREATE_NEW_CONSOLE).spawn().is_ok()
    });
    if !is_started {
        tracing::error!("There is no terminal on this system");
    }
}
