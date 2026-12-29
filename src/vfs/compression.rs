use super::{FileMetadata, Vfs, paths::canonical};
use crate::error::{Result, RunboxError};

impl Vfs {
    // ── Compression ─────────────────────────────────────────────────────────
    //
    // Compresión simple para almacenar archivos grandes en menos memoria.

    /// Escribe un archivo con compresión (usando flate2 deflate).
    pub fn write_compressed(&mut self, path: &str, content: Vec<u8>) -> Result<()> {
        use flate2::Compression;
        use flate2::write::DeflateEncoder;
        use std::io::Write;

        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());

        let error = |err| RunboxError::Vfs(format!("compression failed: {err}"));
        encoder.write_all(&content).map_err(error)?;
        let mut stored = encoder.finish().map_err(error)?;
        if stored.len().saturating_add(4) >= content.len() {
            return self.write(path, content);
        }
        stored.splice(..0, *b"CMP\x01");
        self.store(path, stored, FileMetadata::from_content(&content, 0), true)
    }

    pub fn read_maybe_compressed(&self, path: &str) -> Result<Vec<u8>> {
        use std::io::Read;
        let bytes = self.read(path)?;
        if !self.compressed.contains_key(canonical(path).as_ref()) {
            return Ok(bytes.to_vec());
        }
        let payload = bytes
            .strip_prefix(b"CMP\x01")
            .ok_or_else(|| RunboxError::Vfs("invalid compression marker".into()))?;
        let mut decoder = flate2::read::DeflateDecoder::new(payload);
        let mut result = Vec::new();
        decoder
            .read_to_end(&mut result)
            .map_err(|e| RunboxError::Vfs(format!("decompression failed: {e}")))?;
        Ok(result)
    }
}
