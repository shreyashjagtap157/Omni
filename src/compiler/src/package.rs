//! Package manager support for Omni (Phase 2, DEC-2026-12-20-003).
//!
//! Parses an `omni.toml` manifest, resolves local path dependencies
//! transitively, caches compiled artifacts under `.omni/target/debug/`,
//! and provides the `--pkg <manifest>` CLI integration point for
//! `omni-compile`.

use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Error type for package resolution.
#[derive(Debug, Clone, PartialEq)]
pub struct PackageError {
    pub message: String,
}

pub type PackageResult<T> = Result<T, PackageError>;

/// Parsed `omni.toml` manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub package: PackageSection,
    #[serde(default)]
    pub dependencies: HashMap<String, Dependency>,
    #[serde(default)]
    pub dev_dependencies: HashMap<String, Dependency>,
    #[serde(default)]
    pub features: FeaturesSection,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackageSection {
    pub name: String,
    pub version: String,
    pub edition: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Dependency {
    Simple {
        version: String,
    },
    Detailed {
        #[serde(default)]
        version: Option<String>,
        #[serde(default)]
        path: Option<String>,
        #[serde(default)]
        registry: Option<String>,
    },
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct FeaturesSection {
    #[serde(default)]
    pub default: Vec<String>,
    #[serde(default)]
    pub std: Vec<String>,
}

/// Resolved dependency with its local source path.
#[derive(Debug, Clone)]
pub struct ResolvedDep {
    pub name: String,
    pub source_path: PathBuf,
}

/// Resolve `omni.toml` from `start_dir` walking up to the filesystem root.
pub fn find_manifest(start_dir: &Path) -> PackageResult<PathBuf> {
    let mut dir = start_dir.canonicalize().map_err(|e| PackageError {
        message: format!("cannot canonicalize {start_dir:?}: {e}"),
    })?;
    loop {
        let candidate = dir.join("omni.toml");
        if candidate.exists() {
            return Ok(candidate);
        }
        if !dir.pop() {
            break;
        }
    }
    Err(PackageError {
        message: format!("no omni.toml found at or above {start_dir:?}"),
    })
}

/// Load and parse a manifest file.
pub fn load_manifest(path: &Path) -> PackageResult<Manifest> {
    let text = fs::read_to_string(path).map_err(|e| PackageError {
        message: format!("cannot read {path:?}: {e}"),
    })?;
    toml::from_str(&text).map_err(|e| PackageError {
        message: format!("failed to parse {path:?}: {e}"),
    })
}

/// Resolve local path dependencies of a manifest relative to its directory.
pub fn resolve_dependencies(manifest_path: &Path) -> PackageResult<Vec<ResolvedDep>> {
    let manifest = load_manifest(manifest_path)?;
    let manifest_dir = manifest_path.parent().ok_or_else(|| PackageError {
        message: format!("manifest {manifest_path:?} has no parent directory"),
    })?;

    let mut deps = Vec::new();
    for (name, dep) in &manifest.dependencies {
        let path = match dep {
            Dependency::Detailed { path: Some(p), .. } => p,
            Dependency::Simple { .. } | Dependency::Detailed { path: None, .. } => {
                return Err(PackageError {
                    message: format!(
                        "dependency {name} has no local `path`; only path dependencies are supported in Phase 2"
                    ),
                });
            }
        };
        let resolved = manifest_dir.join(path);
        // Sandbox: reject traversal outside the manifest's directory tree
        // before touching the filesystem (the path may not exist yet).
        if path_escapes(manifest_dir, &resolved) {
            return Err(PackageError {
                message: format!(
                    "dependency {name} path {path} escapes manifest directory {manifest_dir:?}"
                ),
            });
        }
        let canonical = resolved.canonicalize().map_err(|e| PackageError {
            message: format!("dependency path {resolved:?} does not exist: {e}"),
        })?;
        deps.push(ResolvedDep {
            name: name.clone(),
            source_path: canonical,
        });
    }
    Ok(deps)
}

/// Return true if `candidate` escapes `root` lexically (handles `..`
/// segments without touching the filesystem).
fn path_escapes(root: &Path, candidate: &Path) -> bool {
    let Ok(root_canon) = root.canonicalize() else {
        return false;
    };
    let Ok(cand_canon) = candidate.canonicalize() else {
        // Nonexistent path: normalize lexically.
        let parts = candidate.components().peekable();
        let mut normalized = PathBuf::new();
        for comp in parts {
            match comp {
                std::path::Component::ParentDir => {
                    normalized.pop();
                }
                std::path::Component::CurDir => {}
                c => normalized.push(c),
            }
        }
        let Ok(norm_canon) = normalized.canonicalize() else {
            return true;
        };
        return !norm_canon.starts_with(&root_canon);
    };
    !cand_canon.starts_with(&root_canon)
}

/// Cache directory for compiled artifacts: `.omni/target/debug/` relative to
/// the manifest's directory.
pub fn cache_dir(manifest_path: &Path) -> PackageResult<PathBuf> {
    let manifest_dir = manifest_path.parent().ok_or_else(|| PackageError {
        message: format!("manifest {manifest_path:?} has no parent directory"),
    })?;
    Ok(manifest_dir.join(".omni").join("target").join("debug"))
}

/// Resolve dependencies transitively (DFS, alphabetical order for
/// determinism). Returns dependencies in dependency-first order.
pub fn resolve_transitive(
    manifest_path: &Path,
    seen: &mut HashMap<String, PathBuf>,
) -> PackageResult<Vec<ResolvedDep>> {
    let manifest = load_manifest(manifest_path)?;
    let mut result = Vec::new();

    let mut dep_names: Vec<String> = manifest.dependencies.keys().cloned().collect();
    dep_names.sort();

    for name in dep_names {
        if seen.contains_key(&name) {
            continue;
        }
        let dep_path = match &manifest.dependencies[&name] {
            Dependency::Detailed { path: Some(p), .. } => p,
            _ => {
                return Err(PackageError {
                    message: format!("dependency {name} has no local `path`"),
                });
            }
        };
        let manifest_dir = manifest_path.parent().ok_or_else(|| PackageError {
            message: format!("manifest {manifest_path:?} has no parent directory"),
        })?;
        let dep_manifest_path = manifest_dir.join(dep_path).join("omni.toml");
        let dep_manifest_canonical =
            dep_manifest_path.canonicalize().map_err(|e| PackageError {
                message: format!("dependency manifest {dep_manifest_path:?} not found: {e}"),
            })?;
        seen.insert(name.clone(), dep_manifest_canonical.clone());

        // Recurse into the dependency's own dependencies first (dependency-first order).
        let mut child_seen = seen.clone();
        let mut child_deps = resolve_transitive(&dep_manifest_canonical, &mut child_seen)?;
        result.append(&mut child_deps);

        result.push(ResolvedDep {
            name,
            source_path: dep_manifest_canonical
                .parent()
                .ok_or_else(|| PackageError {
                    message: format!(
                        "dependency manifest {dep_manifest_canonical:?} has no parent"
                    ),
                })?
                .to_path_buf(),
        });
        *seen = child_seen;
    }

    Ok(result)
}

/// Cache key path for a compiled dependency artifact: `<cache_dir>/<name>.o`.
pub fn artifact_path(cache_dir: &Path, name: &str) -> PathBuf {
    cache_dir.join(format!("{name}.o"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;

    fn write_manifest(
        root: impl AsRef<Path>,
        name: &str,
        version: &str,
        deps: &[(&str, &str)],
    ) -> PathBuf {
        let mut text = format!(
            "[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2024\"\n\n"
        );
        if !deps.is_empty() {
            text.push_str("[dependencies]\n");
            for (dep_name, dep_path) in deps {
                text.push_str(&format!("{dep_name} = {{ path = \"{dep_path}\" }}\n"));
            }
        }
        let path = root.as_ref().join("omni.toml");
        File::create(&path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        path
    }

    #[test]
    fn test_load_and_resolve_local_deps() {
        let root = std::env::temp_dir().join(format!("omni_pkg_test_{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(root.join("dep_a")).unwrap();
        let manifest_path = write_manifest(&root, "root_pkg", "0.1.0", &[("dep_a", "./dep_a")]);
        let deps = resolve_dependencies(&manifest_path).unwrap();
        assert_eq!(deps.len(), 1);
        assert_eq!(deps[0].name, "dep_a");
        assert!(deps[0].source_path.ends_with("dep_a"));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn test_resolve_transitive_dependency_first_order() {
        let root = std::env::temp_dir().join(format!("omni_pkg_test2_{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        // root -> dep_a -> dep_b
        write_manifest(&root, "root_pkg", "0.1.0", &[("dep_a", "./dep_a")]);
        fs::create_dir_all(root.join("dep_a")).unwrap();
        write_manifest(
            root.join("dep_a"),
            "dep_a",
            "0.1.0",
            &[("dep_b", "./dep_b")],
        );
        fs::create_dir_all(root.join("dep_a").join("dep_b")).unwrap();
        write_manifest(root.join("dep_a").join("dep_b"), "dep_b", "0.1.0", &[]);

        let manifest_path = root.join("omni.toml");
        let mut seen = HashMap::new();
        let deps = resolve_transitive(&manifest_path, &mut seen).unwrap();
        let names: Vec<&str> = deps.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, vec!["dep_b", "dep_a"]);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn test_cache_dir_and_artifact_path() {
        let root = std::env::temp_dir().join(format!("omni_pkg_test3_{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let manifest_path = write_manifest(&root, "pkg", "0.1.0", &[]);
        let cache = cache_dir(&manifest_path).unwrap();
        assert_eq!(cache, root.join(".omni").join("target").join("debug"));
        assert_eq!(
            artifact_path(&cache, "dep_a"),
            root.join(".omni")
                .join("target")
                .join("debug")
                .join("dep_a.o")
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn test_path_traversal_rejected() {
        let root = std::env::temp_dir().join(format!("omni_pkg_test4_{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let manifest_path = write_manifest(&root, "root_pkg", "0.1.0", &[("evil", "../../etc")]);
        let result = resolve_dependencies(&manifest_path);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .message
            .contains("escapes manifest directory"));
        fs::remove_dir_all(&root).ok();
    }
}
