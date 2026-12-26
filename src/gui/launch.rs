//! `rml` without arguments, opened with a double click in a file manager.

/// Whether that is how this process was started. In a terminal, a pipe or a
/// script `rml` without arguments prints its help.
pub fn clicked() -> bool {
    std::env::args_os().len() <= 1 && system::clicked()
}

pub use system::open;

#[cfg(unix)]
mod system {
    use std::fs::Metadata;
    use std::io::IsTerminal;
    use std::os::fd::{AsFd, BorrowedFd};
    use std::os::unix::fs::{FileTypeExt, MetadataExt};

    use crate::shared::Outcome;

    pub fn clicked() -> bool {
        let (input, output, errors) = (std::io::stdin(), std::io::stdout(), std::io::stderr());
        let display = ["WAYLAND_DISPLAY", "DISPLAY"]
            .iter()
            .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()));
        display
            && !input.is_terminal()
            && !output.is_terminal()
            && !errors.is_terminal()
            && !is_read(
                about(output.as_fd()).as_ref(),
                about(errors.as_fd()).as_ref(),
            )
    }

    fn about(stream: BorrowedFd<'_>) -> Option<Metadata> {
        let file = std::fs::File::from(stream.try_clone_to_owned().ok()?);
        file.metadata().ok()
    }

    /// Whether somebody wants the output: it goes to a pipe, or to a file of its
    /// own. One file for output and errors is the log of the desktop session.
    pub(super) fn is_read(output: Option<&Metadata>, errors: Option<&Metadata>) -> bool {
        let Some(output) = output else {
            return false;
        };
        let same = errors.is_some_and(|e| (e.dev(), e.ino()) == (output.dev(), output.ino()));
        output.file_type().is_fifo() || output.is_file() && !same
    }

    pub fn open() -> Outcome<()> {
        crate::gui::run(&crate::gui::GuiArgs::default())
    }
}

#[cfg(windows)]
mod system {
    use std::io::IsTerminal;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    use windows_sys::Win32::System::Console::GetConsoleProcessList;

    use crate::shared::Outcome;

    /// A console with no other process in it was made for this one.
    pub fn clicked() -> bool {
        let mut processes = [0u32; 2];
        // SAFETY: the buffer has the length that is given
        let count = unsafe { GetConsoleProcessList(processes.as_mut_ptr(), 2) };
        count == 1 && std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
    }

    /// Starts `rml gui` with a console that is not shown, and leaves this one,
    /// which closes. Without any console each program started later, such as
    /// `java -version`, would open its own.
    pub fn open() -> Outcome<()> {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let program = std::env::current_exe().map_err(|e| e.to_string())?;
        Command::new(program)
            .arg("gui")
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(drop)
            .map_err(|e| e.to_string())
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::system::is_read;

    #[test]
    fn launch_output_that_is_read() {
        let root = tempfile::tempdir().unwrap();
        let file = |name: &str| {
            let path = root.path().join(name);
            std::fs::write(&path, "").unwrap();
            path.metadata().unwrap()
        };
        let (output, errors) = (file("output"), file("errors"));
        let null = std::fs::metadata("/dev/null").unwrap();
        assert!(is_read(Some(&output), Some(&errors)));
        assert!(is_read(Some(&output), Some(&null)));
        // The log of the session, no output at all, and a closed one
        assert!(!is_read(Some(&output), Some(&output)));
        assert!(!is_read(Some(&null), Some(&null)));
        assert!(!is_read(None, None));
    }
}
