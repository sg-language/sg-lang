// Reading lines and writing the answer.

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, StdoutLock};

// What is read or written at once.
pub const BUFFER: usize = 256 * 1024;

pub struct LineReader {
    reader: BufReader<File>,
}

impl LineReader {
    pub fn open(file: &str) -> io::Result<Self> {
        Ok(Self { reader: BufReader::with_capacity(BUFFER, File::open(file)?) })
    }

    // Reads the next line into `line`, over what it held, without its end; false when there is none.
    pub fn read(&mut self, line: &mut String) -> io::Result<bool> {
        line.clear();
        if self.reader.read_line(line)? == 0 {
            return Ok(false);
        }
        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }
        Ok(true)
    }
}

// The standard output, locked once and written in large pieces.
pub fn output() -> BufWriter<StdoutLock<'static>> {
    BufWriter::with_capacity(BUFFER, io::stdout().lock())
}
