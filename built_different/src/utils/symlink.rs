pub fn is_symlink_valid(cache_path: impl AsRef<std::path::Path>) -> bool {
    let cache_path = cache_path.as_ref();
    if cache_path.exists() {
        if cache_path.is_symlink() {
            if let Ok(link_path) = std::fs::read_link(&cache_path) {
                // Make sure the symlink points to a valid directory
                link_path.is_dir()
            } else {
                // The symlink is broken
                false
            }
        } else {
            // Make sure the cache is a valid directory
            cache_path.is_dir()
        }
    } else {
        // The cache does not exist
        false
    }
}

pub fn create_symlink(
    original: impl AsRef<std::path::Path>,
    link: impl AsRef<std::path::Path>,
) -> anyhow::Result<()> {
    let link = link.as_ref();

    // Make sure the symlink can be created
    if link.exists() {
        if link.is_symlink() {
            // Clean previous symlink
            std::fs::remove_file(link)?;
        } else {
            let is_file = link.is_file();
            anyhow::bail!(
                "Unable to create symlink `{}`: a {} already exists at this path.",
                link.display(),
                if is_file { "file" } else { "directory" }
            );
        }
    }

    // Make sure the parent directory exists
    if let Some(parent) = link.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }

    // Create the symlink
    #[cfg(target_family = "unix")]
    std::os::unix::fs::symlink(original, link)?;
    #[cfg(target_family = "windows")]
    std::os::windows::fs::symlink_dir(original, link)?;

    Ok(())
}
