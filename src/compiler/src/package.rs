//! Package manager support for Omni (Phase 2, DEC-2026-12-20-003).
//!
//! Parses an `omni.toml` manifest, resolves local path dependencies
//! transitively, caches compiled artifacts under `.omni/target/debug/`,
//! and provides the `--pkg <manifest>` CLI integration point for
//! `omni-compile`.

use serde::Deserialize;
use sha2::Digest;
use std::collections::BTreeMap;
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

impl Dependency {
    /// The declared path, if any.
    pub fn path(&self) -> Option<&str> {
        match self {
            Dependency::Detailed { path: Some(p), .. } => Some(p.as_str()),
            _ => None,
        }
    }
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
        let canonical = match dep {
            Dependency::Detailed { path: Some(p), .. } => {
                let resolved = manifest_dir.join(p);
                // Sandbox: reject traversal outside the manifest's directory tree
                // before touching the filesystem (the path may not exist yet).
                if path_escapes(manifest_dir, &resolved) {
                    return Err(PackageError {
                        message: format!(
                            "dependency {name} path {p} escapes manifest directory {manifest_dir:?}"
                        ),
                    });
                }
                resolved.canonicalize().map_err(|e| PackageError {
                    message: format!("dependency path {resolved:?} does not exist: {e}"),
                })?
            }
            Dependency::Simple { version } => {
                resolve_registry_dep(manifest_dir, name, version, None)?
            }
            Dependency::Detailed {
                version,
                path: None,
                registry,
            } => {
                let req = version.as_deref().unwrap_or("*");
                resolve_registry_dep(manifest_dir, name, req, registry.as_deref())?
            }
        };
        deps.push(ResolvedDep {
            name: name.clone(),
            source_path: canonical,
        });
    }
    Ok(deps)
}

/// Resolve a registry dependency by searching `OMNI_REGISTRY_DIR` (if set)
/// or `<manifest_dir>/.omni/registry/<name>/<version>/` for the highest
/// semver version satisfying `version_req`.
pub fn resolve_registry_dep(
    manifest_dir: &Path,
    name: &str,
    version_req: &str,
    _registry: Option<&str>,
) -> PackageResult<PathBuf> {
    let reg_root = std::env::var_os("OMNI_REGISTRY_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir.join(".omni").join("registry"));
    let pkg_dir = reg_root.join(name);
    let entries = fs::read_dir(&pkg_dir).map_err(|e| PackageError {
        message: format!("registry package {name} not found in {pkg_dir:?}: {e}"),
    })?;

    let mut best: Option<((u64, u64, u64), PathBuf)> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let ver_str = entry.file_name().to_string_lossy().to_string();
        if let Ok(true) = version_satisfies(version_req, &ver_str) {
            if let Ok(parsed) = parse_semver(&ver_str) {
                if best.as_ref().is_none_or(|(b, _)| parsed > *b) {
                    best = Some((parsed, path));
                }
            }
        }
    }

    let (_, chosen) = best.ok_or_else(|| PackageError {
        message: format!("no version of {name} satisfying {version_req} in {pkg_dir:?}"),
    })?;
    chosen.canonicalize().map_err(|e| PackageError {
        message: format!("cannot canonicalize registry path {chosen:?}: {e}"),
    })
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

/// Locked dependency entry recorded in `omni.pkg-lock`.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct LockedDep {
    pub version: String,
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum: Option<String>,
}

/// `omni.pkg-lock` file: pinned dependency versions and checksums for
/// reproducible builds (Phase 3 foundation).
#[derive(Debug, Clone, Default, Deserialize, serde::Serialize)]
pub struct LockFile {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dependencies: BTreeMap<String, LockedDep>,
}

/// Parse a simple semver version string into (major, minor, patch).
fn parse_semver(version: &str) -> PackageResult<(u64, u64, u64)> {
    let parts: Vec<&str> = version.trim().split('.').collect();
    if parts.len() != 3 {
        return Err(PackageError {
            message: format!("invalid semver version: {version}"),
        });
    }
    let major = parts[0].parse::<u64>().map_err(|e| PackageError {
        message: format!("invalid semver major in {version}: {e}"),
    })?;
    let minor = parts[1].parse::<u64>().map_err(|e| PackageError {
        message: format!("invalid semver minor in {version}: {e}"),
    })?;
    let patch = parts[2].parse::<u64>().map_err(|e| PackageError {
        message: format!("invalid semver patch in {version}: {e}"),
    })?;
    Ok((major, minor, patch))
}

/// Check whether `candidate` satisfies the semver constraint `req`.
/// Supports exact versions, caret (`^1.2.3`), tilde (`~1.2.3`), and ranges
/// (`>=1.0.0 <2.0.0`).
pub fn version_satisfies(req: &str, candidate: &str) -> PackageResult<bool> {
    let (c_maj, c_min, c_pat) = parse_semver(candidate)?;

    // Split requirement into whitespace-separated clauses.
    let clauses: Vec<&str> = req.split_whitespace().collect();
    if clauses.is_empty() {
        return Err(PackageError {
            message: format!("empty version requirement: {req}"),
        });
    }

    for clause in clauses {
        let clause = clause.trim();
        if clause.is_empty() {
            continue;
        }

        if clause == "*" {
            continue;
        }

        let (op, ver) = if let Some(rest) = clause.strip_prefix(">=") {
            (">=", rest)
        } else if let Some(rest) = clause.strip_prefix("<=") {
            ("<=", rest)
        } else if let Some(rest) = clause.strip_prefix(">") {
            (">", rest)
        } else if let Some(rest) = clause.strip_prefix("<") {
            ("<", rest)
        } else if let Some(rest) = clause.strip_prefix('=') {
            ("=", rest)
        } else if let Some(rest) = clause.strip_prefix('^') {
            ("^", rest)
        } else if let Some(rest) = clause.strip_prefix('~') {
            ("~", rest)
        } else {
            ("=", clause)
        };

        let (r_maj, r_min, r_pat) = parse_semver(ver)?;
        let ok = match op {
            "=" => (c_maj, c_min, c_pat) == (r_maj, r_min, r_pat),
            ">" => (c_maj, c_min, c_pat) > (r_maj, r_min, r_pat),
            "<" => (c_maj, c_min, c_pat) < (r_maj, r_min, r_pat),
            ">=" => (c_maj, c_min, c_pat) >= (r_maj, r_min, r_pat),
            "<=" => (c_maj, c_min, c_pat) <= (r_maj, r_min, r_pat),
            "^" => {
                // Compatible with: >= r, < next major (or next minor if major==0)
                if r_maj > 0 {
                    (c_maj, c_min, c_pat) >= (r_maj, r_min, r_pat) && c_maj == r_maj
                } else if r_min > 0 {
                    (c_maj, c_min, c_pat) >= (r_maj, r_min, r_pat)
                        && c_maj == r_maj
                        && c_min == r_min
                } else {
                    (c_maj, c_min, c_pat) == (r_maj, r_min, r_pat)
                }
            }
            "~" => {
                // Compatible with: >= r, < next minor
                (c_maj, c_min, c_pat) >= (r_maj, r_min, r_pat) && c_maj == r_maj && c_min == r_min
            }
            _ => {
                return Err(PackageError {
                    message: format!("unknown version operator: {op}"),
                })
            }
        };
        if !ok {
            return Ok(false);
        }
    }

    Ok(true)
}

/// Compute a SHA-256 hex digest of a file's contents.
pub fn file_checksum(path: &Path) -> PackageResult<String> {
    use std::io::Read;
    let mut file = fs::File::open(path).map_err(|e| PackageError {
        message: format!("cannot open {path:?}: {e}"),
    })?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf).map_err(|e| PackageError {
            message: format!("cannot read {path:?}: {e}"),
        })?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let result = hasher.finalize();
    Ok(format!("{result:x}"))
}

/// Generate an `omni.pkg-lock` beside the manifest by resolving all
/// dependencies and recording their versions and checksums. Returns the
/// lock file path.
pub fn generate_lockfile(manifest_path: &Path) -> PackageResult<PathBuf> {
    let manifest = load_manifest(manifest_path)?;
    let manifest_dir = manifest_path.parent().ok_or_else(|| PackageError {
        message: format!("manifest {manifest_path:?} has no parent directory"),
    })?;

    let mut deps = BTreeMap::new();
    for (name, dep) in &manifest.dependencies {
        let version = match dep {
            Dependency::Simple { version } => version.clone(),
            Dependency::Detailed { version, .. } => {
                version.clone().unwrap_or_else(|| "0.0.0".to_string())
            }
        };
        let path = match dep {
            Dependency::Detailed { path: Some(p), .. } => Some(p.clone()),
            _ => None,
        };

        let mut checksum = None;
        if let Some(p) = &path {
            let dep_path = manifest_dir.join(p);
            let manifest_candidate = dep_path.join("omni.toml");
            if manifest_candidate.exists() {
                checksum = Some(file_checksum(&manifest_candidate)?);
            } else {
                checksum = Some(file_checksum(&dep_path)?);
            }
        }

        deps.insert(
            name.clone(),
            LockedDep {
                version,
                path,
                checksum,
            },
        );
    }

    let lock = LockFile { dependencies: deps };
    let lock_path = manifest_dir.join("omni.pkg-lock");
    let text = toml::to_string_pretty(&lock).map_err(|e| PackageError {
        message: format!("failed to serialize lockfile: {e}"),
    })?;
    fs::write(&lock_path, text).map_err(|e| PackageError {
        message: format!("cannot write {lock_path:?}: {e}"),
    })?;
    Ok(lock_path)
}

/// Verify that an existing `omni.pkg-lock` still matches the manifest's
/// declared dependencies (version constraints satisfied, checksums unchanged).
pub fn verify_lockfile(manifest_path: &Path) -> PackageResult<bool> {
    let manifest = load_manifest(manifest_path)?;
    let manifest_dir = manifest_path.parent().ok_or_else(|| PackageError {
        message: format!("manifest {manifest_path:?} has no parent directory"),
    })?;
    let lock_path = manifest_dir.join("omni.pkg-lock");

    let lock_text = match fs::read_to_string(&lock_path) {
        Ok(t) => t,
        Err(_) => return Ok(false),
    };
    let lock: LockFile = toml::from_str(&lock_text).map_err(|e| PackageError {
        message: format!("failed to parse {lock_path:?}: {e}"),
    })?;

    for (name, dep) in &manifest.dependencies {
        let Some(locked) = lock.dependencies.get(name) else {
            return Ok(false);
        };

        let req = match dep {
            Dependency::Simple { version } => version.as_str(),
            Dependency::Detailed { version, .. } => version.as_deref().unwrap_or("*"),
        };
        if req != "*" && !version_satisfies(req, &locked.version)? {
            return Ok(false);
        }

        if let Some(p) = &dep.path() {
            if locked.path.as_deref() != Some(*p) {
                return Ok(false);
            }
            let dep_path = manifest_dir.join(p);
            let manifest_candidate = dep_path.join("omni.toml");
            let target = if manifest_candidate.exists() {
                manifest_candidate
            } else {
                dep_path
            };
            if let Some(expected) = &locked.checksum {
                let actual = file_checksum(&target)?;
                if actual != *expected {
                    return Ok(false);
                }
            }
        }
    }

    Ok(true)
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
    fn test_version_satisfies() {
        assert!(version_satisfies("1.2.3", "1.2.3").unwrap());
        assert!(!version_satisfies("1.2.3", "1.2.4").unwrap());
        assert!(version_satisfies("^1.2.3", "1.2.4").unwrap());
        assert!(!version_satisfies("^1.2.3", "2.0.0").unwrap());
        assert!(version_satisfies("~1.2.3", "1.2.4").unwrap());
        assert!(!version_satisfies("~1.2.3", "1.3.0").unwrap());
        assert!(version_satisfies(">=1.0.0 <2.0.0", "1.5.0").unwrap());
        assert!(!version_satisfies(">=1.0.0 <2.0.0", "2.0.0").unwrap());
        assert!(version_satisfies("*", "9.9.9").unwrap());
    }

    #[test]
    fn test_generate_and_verify_lockfile() {
        let root = std::env::temp_dir().join(format!("omni_pkg_test5_{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let manifest_path = write_manifest(&root, "root_pkg", "0.1.0", &[("dep_a", "./dep_a")]);
        fs::create_dir_all(root.join("dep_a")).unwrap();
        write_manifest(root.join("dep_a"), "dep_a", "0.1.0", &[]);

        let lock_path = generate_lockfile(&manifest_path).unwrap();
        assert_eq!(lock_path, root.join("omni.pkg-lock"));
        assert!(verify_lockfile(&manifest_path).unwrap());

        // Tamper: change version constraint so lock no longer matches.
        fs::write(
            &manifest_path,
            "[package]\nname = \"root_pkg\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ndep_a = { path = \"./dep_a\", version = \"9.9.9\" }\n",
        )
        .unwrap();
        assert!(!verify_lockfile(&manifest_path).unwrap());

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

    #[test]
    fn test_resolve_registry_dependency() {
        let root = std::env::temp_dir().join(format!("omni_reg_test_{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let v1 = root
            .join(".omni")
            .join("registry")
            .join("mylib")
            .join("1.0.0");
        let v2 = root
            .join(".omni")
            .join("registry")
            .join("mylib")
            .join("1.2.0");
        fs::create_dir_all(&v1).unwrap();
        fs::create_dir_all(&v2).unwrap();
        write_manifest(&v1, "mylib", "1.0.0", &[]);
        write_manifest(&v2, "mylib", "1.2.0", &[]);

        let manifest_path = root.join("omni.toml");
        fs::write(
            &manifest_path,
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nmylib = { version = \"^1.0.0\" }\n",
        )
        .unwrap();

        let deps = resolve_dependencies(&manifest_path).unwrap();
        assert_eq!(deps.len(), 1);
        assert_eq!(deps[0].name, "mylib");
        assert!(deps[0].source_path.ends_with("1.2.0"));
        fs::remove_dir_all(&root).ok();
    }
}
