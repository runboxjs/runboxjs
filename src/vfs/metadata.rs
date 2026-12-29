use serde::{Deserialize, Serialize};

// ── File Metadata ───────────────────────────────────────────────────────────

/// Metadatos de un archivo en el VFS.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    /// Tamaño en bytes.
    pub size: usize,
    /// Hash del contenido (FNV-1a para rapidez).
    pub content_hash: u64,
    /// Timestamp de creación (ms).
    pub created_at: u64,
    /// Timestamp de última modificación (ms).
    pub modified_at: u64,
    /// Si el archivo contiene datos binarios (no UTF-8 válido).
    pub is_binary: bool,
}

impl FileMetadata {
    pub(super) fn from_content(content: &[u8], now_ms: u64) -> Self {
        Self {
            size: content.len(),
            content_hash: fnv1a_hash(content),
            created_at: now_ms,
            modified_at: now_ms,
            is_binary: std::str::from_utf8(content).is_err(),
        }
    }
}

/// FNV-1a hash — rápido y buena distribución para detección de cambios.
pub(super) fn fnv1a_hash(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &byte in data {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
