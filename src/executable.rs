use std::env;
use std::ffi::OsStr;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{self, Output};

/// An executable that was found on `PATH`.
///
/// Can only be constructed through [`Executable::find`], so every `Executable`
/// refers to an executable that was available on the system.
#[derive(Debug, Clone)]
pub struct Executable {
    path: PathBuf,
}

impl Executable {
    /// Looks up `name` on `PATH`, returning `None` if no executable is found.
    pub fn find(name: &str) -> Option<Self> {
        let path = env::var_os("PATH")?;
        env::split_paths(&path)
            .map(|dir| dir.join(name))
            .find(|candidate| {
                candidate
                    .metadata()
                    .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            })
            .map(|path| Self { path })
    }

    /// Full path of the executable.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Runs the command with `args` and captures its output.
    fn run<I, S>(&self, args: I) -> io::Result<Output>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        process::Command::new(&self.path).args(args).output()
    }

    /// Runs the command with `args` and returns its stdout as a string.
    ///
    /// Fails if the command exits with a non-zero status, using stderr as the error message.
    pub fn output<I, S>(&self, args: I) -> io::Result<String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.output_accepting(args, &[])
    }

    /// Like [`output`](Self::output), but also treats the exit `codes` as success, for
    /// commands that use a non-zero exit code for e.g. "nothing found".
    pub fn output_accepting<I, S>(&self, args: I, codes: &[i32]) -> io::Result<String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let output = self.run(args)?;
        let accepted = output
            .status
            .code()
            .is_some_and(|code| codes.contains(&code));
        if !output.status.success() && !accepted {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(io::Error::other(format!(
                "{} failed ({}): {}",
                self.path.display(),
                output.status,
                stderr.trim()
            )));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_sh() {
        assert!(Executable::find("sh").is_some());
    }

    #[test]
    fn missing_command() {
        assert!(Executable::find("definitely-not-a-real-command-xyz").is_none());
    }

    #[test]
    fn runs_found_command() {
        let sh = Executable::find("sh").unwrap();
        let out = sh.run(["-c", "echo out; echo err >&2; exit 3"]).unwrap();
        assert_eq!(out.stdout, b"out\n");
        assert_eq!(out.stderr, b"err\n");
        assert_eq!(out.status.code(), Some(3));
        assert!(!out.status.success());
    }

    #[test]
    fn output_returns_stdout() {
        let sh = Executable::find("sh").unwrap();
        assert_eq!(sh.output(["-c", "echo hi"]).unwrap(), "hi\n");
    }

    #[test]
    fn output_fails_on_nonzero_exit() {
        let sh = Executable::find("sh").unwrap();
        let err = sh.output(["-c", "echo boom >&2; exit 1"]).unwrap_err();
        assert!(err.to_string().contains("boom"));
    }

    #[test]
    fn output_accepts_given_exit_codes() {
        let sh = Executable::find("sh").unwrap();
        let args = ["-c", "echo partial; exit 104"];
        assert_eq!(sh.output_accepting(args, &[104]).unwrap(), "partial\n");
        assert!(sh.output_accepting(args, &[1]).is_err());
    }
}
