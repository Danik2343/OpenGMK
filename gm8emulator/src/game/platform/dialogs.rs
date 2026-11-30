use std::{
    io::{self, IsTerminal, Write},
    process::Command,
};

/// Displays a blocking message dialog without involving the game's renderer.
pub fn show_message(text: &str, title: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        return windows_message(text, title, false).map(|_| ());
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(result) = linux_dialog(text, title, false) {
            return result.map(|_| ());
        }
    }

    terminal_dialog(text, false).map(|_| ())
}

/// Displays a blocking Yes/No dialog and returns true when the user chooses Yes.
pub fn show_question(text: &str, title: &str) -> Result<bool, String> {
    #[cfg(windows)]
    {
        return windows_message(text, title, true);
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(result) = linux_dialog(text, title, true) {
            return result;
        }
    }

    terminal_dialog(text, true)
}

#[cfg(target_os = "linux")]
fn linux_dialog(text: &str, title: &str, question: bool) -> Option<Result<bool, String>> {
    // zenity uses GTK and follows the active display backend, including Wayland.
    // kdialog is a useful alternative on KDE desktops.
    let zenity = Command::new("zenity")
        .arg(if question { "--question" } else { "--info" })
        .arg(format!("--title={title}"))
        .arg(format!("--text={text}"))
        .output();
    if let Ok(output) = zenity {
        if output.status.success() {
            return Some(Ok(true));
        }
        // zenity uses exit status 1 for an explicit No response. A GTK/display
        // failure also exits nonzero, but includes diagnostics on stderr.
        if question && output.status.code() == Some(1) && output.stderr.is_empty() {
            return Some(Ok(false));
        }
    }

    let mut kdialog = Command::new("kdialog");
    if question {
        kdialog.arg("--yesno");
    } else {
        kdialog.arg("--msgbox");
    }
    let kdialog = kdialog.arg(text).arg("--title").arg(title).output();
    if let Ok(output) = kdialog {
        if output.status.success() {
            return Some(Ok(true));
        }
        if question && output.status.code() == Some(1) && output.stderr.is_empty() {
            return Some(Ok(false));
        }
    }

    // Neither graphical helper was usable; let the caller try an interactive TTY.
    None
}

#[cfg(windows)]
fn windows_message(text: &str, title: &str, question: bool) -> Result<bool, String> {
    use std::{os::windows::ffi::OsStrExt, ptr};

    const MB_OK: u32 = 0x0000;
    const MB_YESNO: u32 = 0x0004;
    const MB_ICONINFORMATION: u32 = 0x0040;
    const MB_ICONQUESTION: u32 = 0x0020;
    const IDYES: i32 = 6;

    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }

    let text: Vec<u16> = std::ffi::OsStr::new(text).encode_wide().chain(Some(0)).collect();
    let title: Vec<u16> = std::ffi::OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let kind = if question { MB_YESNO | MB_ICONQUESTION } else { MB_OK | MB_ICONINFORMATION };
    let result = unsafe { MessageBoxW(ptr::null_mut(), text.as_ptr(), title.as_ptr(), kind) };
    if result == 0 {
        Err("MessageBoxW failed".into())
    } else {
        Ok(result == IDYES)
    }
}

fn terminal_dialog(text: &str, question: bool) -> Result<bool, String> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("no graphical dialog helper is available and stdin/stdout are not terminals".into());
    }

    let mut stdout = io::stdout().lock();
    if question {
        write!(stdout, "{text}\n[Y]es / [N]o: ").map_err(|e| e.to_string())?;
    } else {
        writeln!(stdout, "\n{text}\nPress Enter to continue...").map_err(|e| e.to_string())?;
    }
    stdout.flush().map_err(|e| e.to_string())?;

    let mut answer = String::new();
    io::stdin().read_line(&mut answer).map_err(|e| e.to_string())?;
    if question {
        Ok(matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes"))
    } else {
        Ok(true)
    }
}
