//! The end of a log file, for both interfaces.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use super::text::clean_lines;
use super::{Outcome, error, file_name};

/// The size and time of a file, to see whether it changed.
pub type Stamp = (u64, std::time::SystemTime);
/// `None` if the file is as the stamp says.
pub type Tail = Option<(Vec<String>, Option<Stamp>)>;

/// How much of the end of a log is shown.
const LOG_TAIL: u64 = 1024 * 1024;

pub fn read_tail(path: &Path, known: Option<Stamp>) -> Outcome<Tail> {
    // Never a pipe or a device: reading it could block
    let metadata = match std::fs::metadata(path) {
        Ok(m) if m.is_file() => m,
        _ => {
            let missing = format!("no {} yet", file_name(path));
            return Ok(Some((vec![missing], None)));
        }
    };
    let stamp = metadata.modified().ok().map(|time| (metadata.len(), time));
    if stamp.is_some() && stamp == known {
        return Ok(None);
    }
    let mut file = std::fs::File::open(path).map_err(error)?;
    let start = metadata.len().saturating_sub(LOG_TAIL);
    file.seek(SeekFrom::Start(start)).map_err(error)?;
    let mut bytes = Vec::new();
    file.take(LOG_TAIL).read_to_end(&mut bytes).map_err(error)?;
    let mut text = &bytes[..];
    // The first line is cut off
    if start > 0
        && let Some(end) = text.iter().position(|&b| b == b'\n')
    {
        text = &text[end + 1..];
    }
    Ok(Some((clean_lines(&String::from_utf8_lossy(text)), stamp)))
}
