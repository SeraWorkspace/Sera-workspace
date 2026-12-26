use std::fs;
use std::io;
use std::path::Path;

pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let path = path.as_ref();

    fs::write(path, contents).map_err(|error| explain(path, &error))
}

pub fn explain(path: &Path, error: &io::Error) -> io::Error {
    let hint = match error.kind() {
        io::ErrorKind::NotFound => ", the folder does not exist",
        io::ErrorKind::PermissionDenied if path.is_dir() => ", this path is a folder",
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
    use std::path::PathBuf;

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
        let error = write(&room.0, "x").unwrap_err();

        assert!(error.to_string().contains(&room.0.display().to_string()));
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
