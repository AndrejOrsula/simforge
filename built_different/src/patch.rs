pub fn apply_patches(
    patch_dir: impl AsRef<std::path::Path>,
    target_dir: impl AsRef<std::path::Path>,
) -> Result<(), std::io::Error> {
    walkdir::WalkDir::new(patch_dir)
        .into_iter()
        .filter(|entry| {
            entry
                .as_ref()
                .map(|entry| {
                    entry.file_type().is_file()
                        && entry
                            .path()
                            .extension()
                            .unwrap_or_default()
                            .to_str()
                            .unwrap_or_default()
                            .ends_with("patch")
                })
                .unwrap_or(false)
        })
        .map(|entry| entry.unwrap().path().to_path_buf())
        .try_for_each(|patch| {
            println!("cargo:rerun-if-changed={}", patch.display());
            apply_patch(patch, &target_dir)
        })
}

pub fn apply_patch(
    patch: impl AsRef<std::path::Path>,
    target_dir: impl AsRef<std::path::Path>,
) -> Result<(), std::io::Error> {
    let status = std::process::Command::new("patch")
        .args([
            "--unified",
            "--strip=1",
            "--batch",
            "--follow-symlinks",
            "--ignore-whitespace",
            &format!(
                "--input={}",
                patch.as_ref().canonicalize().unwrap().display()
            ),
            &format!("--directory={}", target_dir.as_ref().display()),
        ])
        .status();
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("patching failed with status: {}", status),
        )),
        Err(err) => Err(err),
    }
}

pub fn is_patch_applied(
    patch: impl AsRef<std::path::Path>,
    target_dir: impl AsRef<std::path::Path>,
) -> bool {
    let status = std::process::Command::new("patch")
        .args([
            "--unified",
            "--strip=1",
            "--batch",
            "--follow-symlinks",
            "--ignore-whitespace",
            "--dry-run",
            "--reverse",
            &format!(
                "--input={}",
                patch.as_ref().canonicalize().unwrap().display()
            ),
            &format!("--directory={}", target_dir.as_ref().display()),
        ])
        .status();
    match status {
        Ok(status) if status.success() => true,
        Ok(_status) => false,
        Err(_) => false,
    }
}

pub fn apply_patches_in_duplicate_dir(
    patch_dir: impl AsRef<std::path::Path>,
    source_dir: impl AsRef<std::path::Path>,
    target_dir: impl AsRef<std::path::Path>,
) -> Result<(), std::io::Error> {
    let patch_dir = patch_dir.as_ref();
    let source_dir = source_dir.as_ref();
    let target_dir = target_dir.as_ref();
    walkdir::WalkDir::new(&patch_dir)
        .into_iter()
        .filter(|entry| {
            entry
                .as_ref()
                .map(|entry| {
                    entry.file_type().is_file()
                        && entry
                            .path()
                            .extension()
                            .unwrap_or_default()
                            .to_str()
                            .unwrap_or_default()
                            .ends_with("patch")
                })
                .unwrap_or(false)
        })
        .for_each(|entry| {
            let entry = entry.unwrap();
            let patch = entry.path();
            println!("cargo:rerun-if-changed={}", patch.display());

            let patched_file_relative = patch
                .canonicalize()
                .unwrap()
                .strip_prefix(patch_dir.canonicalize().unwrap().as_os_str())
                .unwrap()
                .with_file_name(
                    patch
                        .file_name()
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .strip_suffix(".patch")
                        .unwrap(),
                );
            let patched_file_relative = std::path::Path::new(&patched_file_relative);
            let target_copy_file = target_dir.join(&patched_file_relative);

            let parent = target_copy_file.parent().unwrap();
            if !parent.exists() {
                // Make sure the parent directory exists
                std::fs::create_dir_all(parent).unwrap();
            } else if is_patch_applied(&patch, &target_dir) {
                // Skip if the patch is already applied
                return;
            }

            // Copy the file to the duplicate directory
            let target_source_file = source_dir.join(patched_file_relative);
            std::fs::copy(target_source_file, &target_copy_file).unwrap();

            // Apply the patch
            apply_patch(patch, &target_dir).unwrap();
        });
    Ok(())
}
