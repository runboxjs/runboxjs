use crate::{
    error::{Result, RunboxError},
    vfs::Vfs,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ── package.json ──────────────────────────────────────────────────────────────

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct PackageJson {
    pub(super) name: Option<String>,
    pub(super) version: Option<String>,
    pub(super) description: Option<String>,
    pub(super) main: Option<String>,
    pub(super) scripts: HashMap<String, String>,
    pub(super) dependencies: HashMap<String, String>,
    #[serde(rename = "devDependencies")]
    pub(super) dev_dependencies: HashMap<String, String>,
    #[serde(rename = "peerDependencies")]
    pub(super) peer_dependencies: HashMap<String, String>,
    pub(super) workspaces: Option<serde_json::Value>,
}

impl PackageJson {
    pub(super) fn load(vfs: &Vfs) -> Option<Self> {
        vfs.read("/package.json")
            .ok()
            .and_then(|b| serde_json::from_slice(b).ok())
    }

    pub(super) fn save(&self, vfs: &mut Vfs) -> Result<()> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| RunboxError::Runtime(format!("package.json serialization failed: {e}")))?;
        vfs.write("/package.json", json.into_bytes())
    }

    pub(super) fn add_dep(&mut self, name: &str, version: &str, dev: bool) {
        let map = if dev {
            &mut self.dev_dependencies
        } else {
            &mut self.dependencies
        };
        map.insert(name.to_string(), version.to_string());
    }

    pub(super) fn remove_dep(&mut self, name: &str) {
        self.dependencies.remove(name);
        self.dev_dependencies.remove(name);
        self.peer_dependencies.remove(name);
    }
}

#[test]
fn dependency_round_trip() {
    let mut fs = Vfs::new();
    let mut manifest = PackageJson::default();
    manifest.add_dep("tool", "1", true);
    manifest.save(&mut fs).unwrap();
    let mut restored = PackageJson::load(&fs).unwrap();
    assert_eq!(restored.dev_dependencies["tool"], "1");
    restored.remove_dep("tool");
    assert!(restored.dev_dependencies.is_empty());
}
