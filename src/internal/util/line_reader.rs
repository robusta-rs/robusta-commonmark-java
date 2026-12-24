use std::io;

// Same as java.io.BufferedReader
const CHAR_BUFFER_SIZE: usize = 8192;
const EXPECTED_LINE_LENGTH: usize = 80;

/// Reads lines from a reader like [`io::BufRead::lines`] but also returns the line terminators.
///
/// Line terminators can be either a line feed `"\n"`, carriage return `"\r"`, or a carriage return followed by a line
/// feed `"\r\n"`. Call [`Self::get_line_terminator`] after [`Self::read_line`] to obtain the corresponding line
/// terminator. If a stream has a line at the end without a terminator, [`Self::get_line_terminator`] returns `None`.
pub struct LineReader<R> {
    reader: R,
    cbuf: Box<[u8]>,

    position: usize,
    limit: usize,

    line_terminator: Option<&'static str>,
}

impl<R: io::Read> LineReader<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            cbuf: vec![0; CHAR_BUFFER_SIZE].into_boxed_slice(),
            position: 0,
            limit: 0,
            line_terminator: None,
        }
    }

    /// Read a line of text.
    ///
    /// Returns the line, or `None` when the end of the stream has been reached and no more lines can be read.
    ///
    /// # Errors
    ///
    /// When reading fails, or the line is not UTF-8.
    pub fn read_line(&mut self) -> io::Result<Option<String>> {
        let mut sb: Option<Vec<u8>> = None;
        let mut cr = false;

        loop {
            if self.position >= self.limit {
                self.fill()?;
            }

            if cr {
                // We saw a CR before, check if we have CR LF or just CR.
                if self.position < self.limit && self.cbuf[self.position] == b'\n' {
                    self.position += 1;
                    return self.line(sb, Some("\r\n"));
                }
                return self.line(sb, Some("\r"));
            }

            if self.position >= self.limit {
                // End of stream, return either the last line without terminator or `None` for end.
                return self.line(sb, None);
            }

            let start = self.position;
            let mut i = start;
            while i < self.limit {
                match self.cbuf[i] {
                    b'\n' => {
                        self.position = i + 1;
                        let line = self.finish(sb, start, i);
                        return self.line(Some(line), Some("\n"));
                    }
                    b'\r' if i + 1 < self.limit => {
                        // We know what the next character is, so we can check now whether we have
                        // a CR LF or just a CR and return.
                        let line_terminator = if self.cbuf[i + 1] == b'\n' { "\r\n" } else { "\r" };
                        self.position = i + line_terminator.len();
                        let line = self.finish(sb, start, i);
                        return self.line(Some(line), Some(line_terminator));
                    }
                    b'\r' => {
                        // We don't know what the next character is yet, check on next iteration.
                        cr = true;
                        self.position = i + 1;
                        break;
                    }
                    _ => i += 1,
                }
            }

            if self.position < i {
                self.position = i;
            }

            // Haven't found a finished line yet, copy the data from the buffer so that we can fill
            // the buffer again.
            sb.get_or_insert_with(|| Vec::with_capacity(EXPECTED_LINE_LENGTH))
                .extend_from_slice(&self.cbuf[start..i]);
        }
    }

    /// Return the line terminator of the last read line from [`Self::read_line`]: `"\n"`, `"\r"`, `"\r\n"`, or `None`.
    pub fn get_line_terminator(&self) -> Option<&'static str> {
        self.line_terminator
    }

    fn fill(&mut self) -> io::Result<()> {
        let read = loop {
            match self.reader.read(&mut self.cbuf) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                read => break read?,
            }
        };
        if read > 0 {
            self.limit = read;
            self.position = 0;
        }
        Ok(())
    }

    fn line(
        &mut self,
        line: Option<Vec<u8>>,
        line_terminator: Option<&'static str>,
    ) -> io::Result<Option<String>> {
        self.line_terminator = line_terminator;
        line.map(String::from_utf8)
            .transpose()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    fn finish(&self, sb: Option<Vec<u8>>, start: usize, end: usize) -> Vec<u8> {
        let rest = &self.cbuf[start..end];
        match sb {
            None => rest.to_vec(),
            Some(mut sb) => {
                sb.extend_from_slice(rest);
                sb
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::{CHAR_BUFFER_SIZE, LineReader};

    #[test]
    fn test_read_line() {
        assert_lines(&[]);

        for eol in ["\n", "\r\n", "\r"] {
            assert_lines(&[("", Some(eol))]);
            assert_lines(&[("foo", Some(eol)), ("bar", Some(eol))]);
            assert_lines(&[("foo", Some(eol)), ("bar", None)]);
            assert_lines(&[("", Some(eol)), ("", Some(eol))]);
            assert_lines(&[(&"a".repeat(CHAR_BUFFER_SIZE - 2), Some(eol))]);
            assert_lines(&[(&"a".repeat(CHAR_BUFFER_SIZE - 1), Some(eol))]);
            assert_lines(&[(&"a".repeat(CHAR_BUFFER_SIZE), Some(eol))]);
            assert_lines(&[(&("a".repeat(CHAR_BUFFER_SIZE) + "b"), Some(eol))]);
        }

        assert_lines(&[("", Some("\n")), ("", Some("\r")), ("", Some("\r\n")), ("", Some("\n"))]);
        assert_lines(&[
            ("what", Some("\r")),
            ("are", Some("\r")),
            ("", Some("\r")),
            ("you", Some("\r\n")),
            ("", Some("\r\n")),
            ("even", Some("\n")),
            ("doing", None),
        ]);
    }

    /// A character can be split between two reads, but not left incomplete.
    #[test]
    fn test_utf8() {
        assert_lines(&[(&("a".repeat(CHAR_BUFFER_SIZE - 1) + "ä"), Some("\n")), ("日", None)]);

        let error = LineReader::new(&b"\xC3\n\xA4"[..]).read_line().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[track_caller]
    fn assert_lines(expected: &[(&str, Option<&str>)]) {
        let input: String =
            expected.iter().flat_map(|(line, eol)| [*line, eol.unwrap_or_default()]).collect();

        assert_reader_lines(input.as_bytes(), expected);
        assert_reader_lines(SlowReader { s: input.as_bytes(), interrupted: false }, expected);
    }

    #[track_caller]
    fn assert_reader_lines<R: io::Read>(reader: R, expected: &[(&str, Option<&str>)]) {
        let mut line_reader = LineReader::new(reader);
        let mut lines = Vec::new();
        while let Some(line) = line_reader.read_line().unwrap() {
            lines.push((line, line_reader.get_line_terminator()));
        }
        assert_eq!(line_reader.get_line_terminator(), None);
        let lines: Vec<_> = lines.iter().map(|(line, eol)| (line.as_str(), *eol)).collect();
        assert_eq!(lines, expected);
    }

    /// Reader that only reads 1 byte at a time, and is interrupted before each, to test the corner cases.
    struct SlowReader<'s> {
        s: &'s [u8],
        interrupted: bool,
    }

    impl io::Read for SlowReader<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.interrupted = !self.interrupted;
            if self.interrupted {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let len = buf.len().min(1);
            self.s.read(&mut buf[..len])
        }
    }
}
