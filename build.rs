//! Include every Markdown guide in the doctest suite.

use std::{env, fmt::Write, fs, io, path::Path};

fn collect_pages(directory: &Path, pages: &mut Vec<std::path::PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_pages(&path, pages)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(fs::canonicalize(path)?);
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=docs");
    let mut pages = Vec::new();
    collect_pages(Path::new("docs"), &mut pages)?;
    pages.sort();

    let mut tests = String::new();
    for (index, path) in pages.iter().enumerate() {
        let path = path.to_str().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "guide paths must be UTF-8")
        })?;
        writeln!(
            tests,
            "#[doc = include_str!({path:?})]\nmod page_{index} {{}}"
        )?;
    }
    fs::write(
        Path::new(&env::var("OUT_DIR")?).join("documentation.rs"),
        tests,
    )?;
    Ok(())
}
