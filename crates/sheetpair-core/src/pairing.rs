//! Finds workbooks in two folders and pairs them by (relative) file name.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::error::CompareError;
use crate::model::{FileEntry, FilePair, PairingResult};
use crate::options::PairingOptions;

struct Found {
    rel: String,
    path: PathBuf,
    size: u64,
    modified_ms: Option<i64>,
}

pub fn pair_folders(left: &Path, right: &Path, o: &PairingOptions) -> Result<PairingResult, CompareError> {
    let l = scan(left, o)?;
    let r = scan(right, o)?;
    let mut warnings = Vec::new();

    // BTreeMap keeps a stable, sorted order for the UI and reports.
    let mut map: BTreeMap<String, FilePair> = BTreeMap::new();
    for (side_is_left, found, root) in [(true, l, left), (false, r, right)] {
        for f in found {
            let key = pair_key(&f.rel, o);
            let entry = FileEntry {
                path: f.path.display().to_string(),
                size: f.size,
                modified_ms: f.modified_ms,
            };
            let pair = map.entry(key.clone()).or_insert_with(|| FilePair {
                key: key.clone(),
                name: f.rel.clone(),
                left: None,
                right: None,
            });
            let slot = if side_is_left { &mut pair.left } else { &mut pair.right };
            if let Some(existing) = slot {
                let (dir, a, b) = (root.display(), &existing.path, &entry.path);
                warnings.push(crate::tx!(
                    "{dir} 폴더에서 같은 이름으로 취급되는 파일이 여러 개입니다: '{a}' 와 '{b}' (앞의 파일만 비교)",
                    "Several files in {dir} count as the same name: '{a}' and '{b}' (only the first is compared)"
                ));
            } else {
                *slot = Some(entry);
            }
        }
    }
    Ok(PairingResult {
        left_root: left.display().to_string(),
        right_root: right.display().to_string(),
        pairs: map.into_values().collect(),
        warnings,
    })
}

fn pair_key(rel: &str, o: &PairingOptions) -> String {
    let mut k = rel.replace('\\', "/");
    if o.ignore_extension
        && let Some(dot) = k.rfind('.')
            && dot > k.rfind('/').map_or(0, |s| s + 1) {
                k.truncate(dot);
            }
    if o.case_insensitive_names {
        k = k.to_lowercase();
    }
    k
}

fn scan(root: &Path, o: &PairingOptions) -> Result<Vec<Found>, CompareError> {
    if !root.is_dir() {
        return Err(CompareError::folder_text(
            root,
            crate::i18n::Text::new("폴더가 아니거나 존재하지 않습니다", "not a folder, or it does not exist"),
        ));
    }
    let exts: Vec<String> = o.extensions.iter().map(|e| e.trim_start_matches('.').to_lowercase()).collect();
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let rd = fs::read_dir(&dir).map_err(|e| CompareError::folder(&dir, e))?;
        for ent in rd {
            let ent = ent.map_err(|e| CompareError::folder(&dir, e))?;
            let path = ent.path();
            let name = ent.file_name().to_string_lossy().into_owned();
            if o.ignore_temp_files && (name.starts_with("~$") || name.starts_with('.')) {
                continue;
            }
            let ft = match ent.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            if ft.is_dir() {
                if o.recursive {
                    stack.push(path);
                }
                continue;
            }
            let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            if !exts.contains(&ext) {
                continue;
            }
            let meta = fs::metadata(&path).ok();
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            out.push(Found {
                rel,
                size: meta.as_ref().map_or(0, |m| m.len()),
                modified_ms: meta
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as i64),
                path,
            });
        }
    }
    // Deterministic winner when two files collide on the same key.
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(out)
}

/// Byte-for-byte equality, checked size-first.
pub fn same_bytes(a: &Path, b: &Path) -> bool {
    use std::io::Read;
    let (Ok(ma), Ok(mb)) = (fs::metadata(a), fs::metadata(b)) else {
        return false;
    };
    if ma.len() != mb.len() {
        return false;
    }
    let (Ok(fa), Ok(fb)) = (fs::File::open(a), fs::File::open(b)) else {
        return false;
    };
    let (mut ra, mut rb) = (std::io::BufReader::new(fa), std::io::BufReader::new(fb));
    let (mut ba, mut bb) = (vec![0u8; 64 * 1024], vec![0u8; 64 * 1024]);
    loop {
        let na = match read_full(&mut ra, &mut ba) {
            Ok(n) => n,
            Err(_) => return false,
        };
        let nb = match read_full(&mut rb, &mut bb) {
            Ok(n) => n,
            Err(_) => return false,
        };
        if na != nb || ba[..na] != bb[..nb] {
            return false;
        }
        if na == 0 {
            return true;
        }
    }

    fn read_full(r: &mut impl Read, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut n = 0;
        while n < buf.len() {
            match r.read(&mut buf[n..])? {
                0 => break,
                k => n += k,
            }
        }
        Ok(n)
    }
}
