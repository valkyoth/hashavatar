use std::io::Write;

use sanitization::wipe;

use crate::FormatError;

pub(crate) struct CountingWriter<'a, W> {
    inner: Option<&'a mut W>,
    written: usize,
}

impl<'a, W> CountingWriter<'a, W> {
    pub(crate) const fn new(inner: &'a mut W) -> Self {
        Self {
            inner: Some(inner),
            written: 0,
        }
    }

    // Some encoders write trailers in Drop. Do not call a panicking writer
    // again during unwinding. Ordinary I/O errors still allow retries.
    fn with_writer<T>(
        &mut self,
        f: impl FnOnce(&mut W) -> std::io::Result<T>,
    ) -> std::io::Result<T> {
        let writer = self.inner.take().ok_or(std::io::ErrorKind::BrokenPipe)?;
        let result = f(writer);
        self.inner = Some(writer);
        result
    }

    pub(crate) const fn written(&self) -> usize {
        self.written
    }
}

impl<W: Write> Write for CountingWriter<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let written = self.with_writer(|inner| inner.write(bytes))?;
        if written > bytes.len() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "writer reported more bytes than supplied",
            ));
        }
        self.written = self
            .written
            .checked_add(written)
            .ok_or_else(|| std::io::Error::other("encoded output length overflow"))?;
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.with_writer(Write::flush)
    }
}

pub(crate) struct SanitizingWriter {
    bytes: Vec<u8>,
    append_only: bool,
}

impl SanitizingWriter {
    #[cfg(feature = "avif")]
    pub(crate) fn from_encoded(bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            append_only: false,
        }
    }

    #[cfg(feature = "avif")]
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(crate) fn try_with_capacity(capacity: usize) -> Result<Self, FormatError> {
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(capacity)
            .map_err(|_| FormatError::Allocation)?;
        Ok(Self {
            bytes,
            append_only: true,
        })
    }

    pub(crate) fn into_inner(mut self) -> Result<Vec<u8>, FormatError> {
        if self.bytes.capacity() == self.bytes.len() {
            return Ok(core::mem::take(&mut self.bytes));
        }
        let mut compact = Vec::new();
        compact
            .try_reserve_exact(self.bytes.len())
            .map_err(|_| FormatError::Allocation)?;
        compact.extend_from_slice(&self.bytes);
        // Only our append-only writer has never touched the spare pages.
        // Leave codec-provided buffers and all error paths to the full Drop wipe.
        if self.append_only {
            wipe::bytes(&mut self.bytes);
            self.bytes = Vec::new();
        }
        Ok(compact)
    }
}

impl Write for SanitizingWriter {
    fn write(&mut self, input: &[u8]) -> std::io::Result<usize> {
        let required = self
            .bytes
            .len()
            .checked_add(input.len())
            .ok_or_else(|| std::io::Error::other("encoded output length overflow"))?;
        if required > self.bytes.capacity() {
            let mut replacement = Vec::new();
            replacement
                .try_reserve_exact(required)
                .map_err(std::io::Error::other)?;
            replacement.extend_from_slice(&self.bytes);
            wipe::vec(&mut self.bytes);
            self.bytes = replacement;
        }
        self.bytes.extend_from_slice(input);
        Ok(input.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Drop for SanitizingWriter {
    fn drop(&mut self) {
        wipe::vec(&mut self.bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{ErrorKind, Result};

    #[test]
    fn append_only_success_compacts_only_the_written_prefix()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let mut writer = SanitizingWriter::try_with_capacity(2048 * 2048 * 4)?;
        writer.write_all(b"first")?;
        writer.write_all(b"second")?;
        let bytes = writer.into_inner()?;
        assert_eq!(bytes, b"firstsecond");
        assert_eq!(bytes.capacity(), bytes.len());
        Ok(())
    }

    #[cfg(feature = "avif")]
    #[test]
    fn codec_buffers_are_not_assumed_append_only() -> std::result::Result<(), FormatError> {
        let mut bytes = vec![1; 1024];
        bytes.truncate(3);
        let writer = SanitizingWriter::from_encoded(bytes);
        assert!(!writer.append_only);
        let compact = writer.into_inner()?;
        assert_eq!(compact, [1; 3]);
        assert_eq!(compact.capacity(), compact.len());
        Ok(())
    }

    #[test]
    fn ordinary_interruption_does_not_disable_writer() -> Result<()> {
        #[derive(Default)]
        struct Retry(bool, Vec<u8>);
        impl Write for Retry {
            fn write(&mut self, data: &[u8]) -> Result<usize> {
                if !std::mem::replace(&mut self.0, true) {
                    return Err(ErrorKind::Interrupted.into());
                }
                self.1.write(data)
            }

            fn flush(&mut self) -> Result<()> {
                self.1.flush()
            }
        }
        let mut output = Retry::default();
        let mut counted = CountingWriter::new(&mut output);
        counted.write_all(b"image")?;
        counted.flush()?;
        assert_eq!(counted.written(), 5);
        assert_eq!(output.1, b"image");
        Ok(())
    }
}
