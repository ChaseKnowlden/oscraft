use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, ExitCode};

const USAGE: &str = "Usage: lfs-linux-headers <linux-source-directory> <lfs-root>";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [help] if help == "--help" || help == "-h" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        [source, root] => match install(Path::new(source), Path::new(root)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("lfs-linux-headers: {error}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn install(source: &Path, root: &Path) -> Result<(), Box<dyn Error>> {
    let source = source.canonicalize()?;
    if !source.join("Makefile").is_file() {
        return Err(format!("{} has no kernel Makefile", source.display()).into());
    }
    let root = root.canonicalize()?;
    if !root.is_dir() || root.parent().is_none() {
        return Err(format!("{} must be a dedicated LFS root directory", root.display()).into());
    }
    let exported = source.join("usr/include");
    let usr = root.join("usr");
    let destination = usr.join("include");
    if destination.starts_with(&source) {
        return Err("the LFS include directory must be outside the kernel source tree".into());
    }

    for target in ["mrproper", "headers"] {
        let status = Command::new("make")
            .current_dir(&source)
            .args([target, "ARCH=x86", "O=."])
            .status()
            .map_err(|error| format!("could not run make {target}: {error}"))?;
        if !status.success() {
            return Err(format!("make {target} failed with {status}").into());
        }
    }

    prune(&exported)?;
    ensure_directory(&usr)?;
    copy_headers(&exported, &destination)
}

fn prune(directory: &Path) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            prune(&entry.path())?;
        } else if kind.is_file() && !entry.file_name().as_encoded_bytes().ends_with(b".h") {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

fn ensure_directory(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err(io::Error::other(format!(
            "{} is not a directory",
            path.display()
        ))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => fs::create_dir(path),
        Err(error) => Err(error),
    }
}

fn copy_headers(source: &Path, destination: &Path) -> Result<(), Box<dyn Error>> {
    ensure_directory(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let output = destination.join(entry.file_name());
        if kind.is_dir() {
            copy_headers(&entry.path(), &output)?;
        } else if kind.is_file() {
            match fs::symlink_metadata(&output) {
                Ok(metadata) if metadata.is_file() => {}
                Ok(_) => return Err(format!("{} is not a regular file", output.display()).into()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
            fs::copy(entry.path(), output)?;
        } else {
            return Err(format!(
                "unexpected entry in kernel headers: {}",
                entry.path().display()
            )
            .into());
        }
    }
    Ok(())
}
