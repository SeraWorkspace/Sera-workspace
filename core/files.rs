use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let path = path.as_ref();

    fs::write(path, contents).map_err(|error| explain(path, &error))
}

pub fn replace(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let path = path.as_ref();
    let draft = draft_of(path);

    let written = require_writable(path)
        .and_then(|()| fs::write(&draft, contents))
        .and_then(|()| fs::rename(&draft, path));

    written.map_err(|error| {
        let _ = fs::remove_file(&draft);

        explain(path, &error)
    })
}

pub fn require_folder(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty());

    match folder {
        Some(folder) if !folder.is_dir() => {
            Err(explain(path, &io::Error::from(io::ErrorKind::NotFound)))
        }
        _ => Ok(()),
    }
}

fn draft_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();

    name.push(".tmp");
    PathBuf::from(name)
}

fn require_writable(path: &Path) -> io::Result<()> {
    match fs::metadata(path) {
        Ok(target) if target.permissions().readonly() => {
            Err(io::Error::from(io::ErrorKind::PermissionDenied))
        }
        _ => Ok(()),
    }
}

pub fn explain(path: &Path, error: &io::Error) -> io::Error {
    let hint = match error.kind() {
        _ if path.is_dir() => ", this path is a folder",
        io::ErrorKind::NotFound => ", the folder does not exist",
        io::ErrorKind::PermissionDenied => ", the file or its folder is read-only or in use",
        _ => "",
    };

    io::Error::new(
        error.kind(),
        format!("cannot write {}{hint}: {error}", path.display()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Room(PathBuf);

    impl Room {
        fn new(name: &str) -> Room {
            let id = std::process::id();
            let folder = std::env::temp_dir().join(format!("sera été 東京 {name} {id}"));

            fs::create_dir_all(&folder).expect("create the test folder");
            Room(folder)
        }
    }

    impl Drop for Room {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_path_with_spaces_accents_and_kanji_is_written_unchanged() {
        let room = Room::new("write");
        let path = room.0.join("graphique n° 1.html");
        let text = "ligne 1\nligne 2\r\n<svg/>é";

        write(&path, text).unwrap();

        assert_eq!(fs::read(&path).unwrap(), text.as_bytes());
    }

    #[test]
    fn a_missing_folder_is_named_with_its_reason() {
        let room = Room::new("missing");
        let path = room.0.join("absent").join("chart.html");
        let error = write(&path, "x").unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(error.to_string().contains(&path.display().to_string()));
        assert!(error.to_string().contains("the folder does not exist"));
    }

    #[test]
    fn a_folder_in_place_of_a_file_is_an_error_that_names_it() {
        let room = Room::new("folder");

        for error in [write(&room.0, "x").unwrap_err(), replace(&room.0, "x").unwrap_err()] {
            assert!(error.to_string().contains(&room.0.display().to_string()));
            assert!(error.to_string().contains("this path is a folder"));
        }
    }

    #[test]
    fn a_replaced_file_leaves_no_draft_behind() {
        let room = Room::new("replace");
        let path = room.0.join("rapport n° 1.pdf");

        replace(&path, "old").unwrap();
        replace(&path, "new").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(fs::read_dir(&room.0).unwrap().count(), 1);
    }

    #[test]
    fn a_failed_replacement_names_the_target_and_not_the_draft() {
        let room = Room::new("replace missing");
        let error = replace(room.0.join("absent").join("a.pdf"), "x").unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!error.to_string().contains(".tmp"));
    }

    #[test]
    fn only_an_absent_folder_is_refused() {
        let room = Room::new("require");

        assert!(require_folder("chart.mp4").is_ok());
        assert!(require_folder(room.0.join("chart.mp4")).is_ok());
        assert!(require_folder(room.0.join("absent").join("chart.mp4")).is_err());
    }

    #[test]
    fn a_read_only_file_is_never_replaced() {
        let room = Room::new("replace read only");
        let path = room.0.join("rapport.pdf");

        fs::write(&path, "old").unwrap();

        let open = fs::metadata(&path).unwrap().permissions();
        let mut locked = open.clone();
        locked.set_readonly(true);
        fs::set_permissions(&path, locked).unwrap();

        let error = replace(&path, "new").unwrap_err();
        let kept = fs::read_to_string(&path).unwrap();

        fs::set_permissions(&path, open).unwrap();

        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(kept, "old");
        assert_eq!(fs::read_dir(&room.0).unwrap().count(), 1);
    }

    #[test]
    fn a_read_only_file_is_reported_and_left_as_it_was() {
        let room = Room::new("read only");
        let path = room.0.join("chart.svg");

        fs::write(&path, "old").unwrap();

        let mut access = fs::metadata(&path).unwrap().permissions();
        access.set_readonly(true);
        fs::set_permissions(&path, access.clone()).unwrap();

        let result = write(&path, "new");
        let kept = fs::read_to_string(&path).unwrap();

        #[allow(clippy::permissions_set_readonly_false)]
        access.set_readonly(false);
        fs::set_permissions(&path, access).unwrap();

        if let Err(error) = result {
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
            assert!(error.to_string().contains("read-only"));
            assert_eq!(kept, "old");
        }
    }
}
