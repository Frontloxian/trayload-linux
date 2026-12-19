use std::{fs, io::Read, os::unix::fs::PermissionsExt, path::Path};

pub(crate) fn is_native_program(path: &Path) -> bool {
    path.is_absolute()
        && !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        && fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

pub(crate) fn stage_appimage(download: &Path, target: &Path) -> std::io::Result<()> {
    let mut header = [0; 11];
    fs::File::open(download)?.read_exact(&mut header)?;
    if &header[..4] != b"\x7fELF" || &header[8..] != b"AI\x02" {
        return Err(std::io::Error::other("not a type 2 AppImage"));
    }
    fs::copy(download, target)?;
    fs::set_permissions(target, fs::Permissions::from_mode(0o755))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn stages_an_appimage_as_an_executable() {
        let root = std::env::temp_dir().join(format!("trayload-appimage-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let download = root.join("download");
        let target = root.join("test.AppImage");
        fs::write(&download, b"not an appimage").unwrap();
        assert!(stage_appimage(&download, &target).is_err());
        assert!(!target.exists());

        let header = b"\x7fELF\x02\x01\x01\x00AI\x02";
        fs::write(&download, header).unwrap();
        stage_appimage(&download, &target).unwrap();
        assert_eq!(fs::read(&target).unwrap(), header);
        assert!(is_native_program(&target));
        fs::set_permissions(&target, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!is_native_program(&target));
        fs::remove_dir_all(root).unwrap();
    }
}
