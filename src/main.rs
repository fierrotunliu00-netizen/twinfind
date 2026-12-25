use anyhow::{Context, Result};
use clap::Parser;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs::File, io::{BufReader, Read}, path::PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
#[command(name = "twinfind", version, about = "Find duplicate files by content without deleting anything")]
struct Args {
    /// Folder to scan
    path: PathBuf,
    /// Ignore files smaller than this many bytes (default: 1)
    #[arg(long, default_value_t = 1)]
    min_size: u64,
    /// Print machine-readable JSON instead of the human report
    #[arg(long)]
    json: bool,
}

#[derive(Serialize)]
struct DuplicateGroup {
    sha256: String,
    size_bytes: u64,
    files: Vec<String>,
}

fn hash_file(path: &std::path::Path) -> Result<String> {
    let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 { break; }
        hasher.update(&buffer[..count]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn main() -> Result<()> {
    let args = Args::parse();
    anyhow::ensure!(args.path.is_dir(), "not a directory: {}", args.path.display());

    // Group by size first, so only equal-sized files need expensive hashing.
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for entry in WalkDir::new(&args.path).follow_links(false).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() { continue; }
        let metadata = match entry.metadata() { Ok(m) => m, Err(e) => { eprintln!("warning: {}: {e}", entry.path().display()); continue; } };
        if metadata.len() >= args.min_size {
            by_size.entry(metadata.len()).or_default().push(entry.into_path());
        }
    }

    let mut groups = Vec::new();
    for (size, paths) in by_size.into_iter().filter(|(_, paths)| paths.len() > 1) {
        let mut by_hash: HashMap<String, Vec<String>> = HashMap::new();
        for path in paths {
            match hash_file(&path) {
                Ok(hash) => by_hash.entry(hash).or_default().push(path.to_string_lossy().into_owned()),
                Err(error) => eprintln!("warning: {error:#}"),
            }
        }
        for (sha256, mut files) in by_hash.into_iter().filter(|(_, files)| files.len() > 1) {
            files.sort();
            groups.push(DuplicateGroup { sha256, size_bytes: size, files });
        }
    }
    groups.sort_by(|a, b| a.files[0].cmp(&b.files[0]));

    if args.json {
        println!("{}", serde_json::to_string_pretty(&groups)?);
    } else if groups.is_empty() {
        println!("No duplicate files found.");
    } else {
        let mut reclaimable = 0_u64;
        for (index, group) in groups.iter().enumerate() {
            println!("\nGroup {} — {} ({} bytes each)", index + 1, &group.sha256[..12], group.size_bytes);
            for file in &group.files { println!("  {file}"); }
            reclaimable = reclaimable.saturating_add(group.size_bytes.saturating_mul((group.files.len() - 1) as u64));
        }
        println!("\n{} duplicate group(s); up to {} bytes could be saved by keeping one copy per group.", groups.len(), reclaimable);
        println!("TwinFind only reports files. It does not delete or modify anything.");
    }
    Ok(())
}
