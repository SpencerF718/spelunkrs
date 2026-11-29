use std::error::Error;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;

/// Errors that can occur while acquiring text from an input.
#[derive(Debug)]
pub enum InputError {
    /// An underlying I/O error occurred.
    Io(std::io::Error),
    /// The file type is unsupported or does not have an implemented extractor.
    UnsupportedFileType(String),
    /// The file path is unsupported.
    UnsupportedPath(PathBuf),
}

impl From<std::io::Error> for InputError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "IO error: {error}"),
            Self::UnsupportedFileType(extension) if extension.is_empty() => {
                write!(f, "missing extension")
            }
            Self::UnsupportedFileType(extension) => write!(f, "unknown extension: {extension}"),
            Self::UnsupportedPath(path) => write!(f, "unsupported path: {}", path.display()),
        }
    }
}

impl Error for InputError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::UnsupportedFileType(_) | Self::UnsupportedPath(_) => None,
        }
    }
}

/// Represents the supported file format categories for language input.
#[derive(Debug, PartialEq, Eq)]
pub enum FileType {
    /// Plain text, Markdown notes, or subtitle files (`.md`, `.txt`, `.srt`, `.vtt`, `.csv`, `.tsv`).
    Text,
    /// Audio or video files for speech transcription (`.mp3`, `.wav`, `.m4a`, `.mp4`, `.mkv`, etc.).
    Media,
    /// Anki flashcard deck packages or databases (`.apkg`, `.colpkg`, `.anki2`, `.anki21`).
    Anki,
    /// PDF documents for OCR or text extraction (`.pdf`).
    Pdf,
    /// EPUB e-books (`.epub`).
    Epub,
}

impl FileType {
    /// Supported file extensions for plain text, Markdown notes, and subtitles.
    pub const TEXT_EXTENSIONS: &[&str] = &["md", "markdown", "txt", "srt", "vtt", "csv", "tsv"];

    /// Supported file extensions for audio and video media.
    pub const MEDIA_EXTENSIONS: &[&str] = &[
        "mp3", "wav", "m4a", "flac", "ogg", "opus", "aac", "wma", "mp4", "mkv", "webm", "mov",
        "avi",
    ];

    /// Supported file extensions for Anki flashcard decks and databases.
    pub const ANKI_EXTENSIONS: &[&str] = &["apkg", "colpkg", "anki2", "anki21"];

    /// Supported file extensions for PDF documents.
    pub const PDF_EXTENSIONS: &[&str] = &["pdf"];

    /// Supported file extensions for EPUB e-books.
    pub const EPUB_EXTENSIONS: &[&str] = &["epub"];

    /// Determines the [`FileType`] from a filesystem path by inspecting its extension.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::UnsupportedFileType`] if the file has an unknown or
    /// unsupported extension.
    ///
    /// # Examples
    ///
    /// ```
    /// use spelunkrs::FileType;
    ///
    /// assert_eq!(FileType::from_path("note.md").unwrap(), FileType::Text);
    /// assert_eq!(FileType::from_path("audio.mp3").unwrap(), FileType::Media);
    /// assert!(FileType::from_path("program.exe").is_err());
    /// ```
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, InputError> {
        let extension = file_extension(path.as_ref());

        match extension.as_str() {
            extension_slice if Self::TEXT_EXTENSIONS.contains(&extension_slice) => {
                Ok(FileType::Text)
            }
            extension_slice if Self::MEDIA_EXTENSIONS.contains(&extension_slice) => {
                Ok(FileType::Media)
            }
            extension_slice if Self::ANKI_EXTENSIONS.contains(&extension_slice) => {
                Ok(FileType::Anki)
            }
            extension_slice if Self::PDF_EXTENSIONS.contains(&extension_slice) => Ok(FileType::Pdf),
            extension_slice if Self::EPUB_EXTENSIONS.contains(&extension_slice) => {
                Ok(FileType::Epub)
            }
            _ => Err(InputError::UnsupportedFileType(extension)),
        }
    }

    /// Returns `true` if this [`FileType`] currently has an implemented text extractor.
    ///
    /// # Examples
    ///
    /// ```
    /// use spelunkrs::FileType;
    ///
    /// assert!(FileType::Text.is_supported());
    /// ```
    pub fn is_supported(&self) -> bool {
        matches!(self, FileType::Text)
    }
}

/// Extracts raw text from a supported input file.
///
/// # Errors
///
/// Returns [`InputError::Io`] if the file cannot be read, or
/// [`InputError::UnsupportedFileType`] if the format has no text extractor.
pub(crate) fn extract_text(path: impl AsRef<Path>) -> Result<String, InputError> {
    let path = path.as_ref();

    match FileType::from_path(path)? {
        FileType::Text => Ok(std::fs::read_to_string(path)?),
        _ => Err(InputError::UnsupportedFileType(file_extension(path))),
    }
}

/// Returns the lowercase file extension for `path`, or an empty string if none is present.
fn file_extension(path: &Path) -> String {
    path.extension()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or("")
        .to_lowercase()
}

/// Returns `true` if the final path component starts with `.` (hidden file/directory convention).
pub(crate) fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|name| name.starts_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_text_preserves_markdown_formatting() {
        let path = std::env::temp_dir().join(format!(
            "extract_text_preserves_markdown_formatting-{}.md",
            std::process::id()
        ));
        let content = "# 测试\n\n**测试**";

        std::fs::write(&path, content).unwrap();
        let result = extract_text(&path);
        let _ = std::fs::remove_file(&path);

        assert_eq!(result.unwrap(), content);
    }

    #[test]
    fn extract_text_rejects_mp3_files() {
        let result = extract_text("audio.mp3");

        match result {
            Err(InputError::UnsupportedFileType(extension)) => {
                assert_eq!(extension, "mp3");
            }
            other => panic!("Expected UnsupportedFileType(\"mp3\"), got {other:?}"),
        }
    }

    #[test]
    fn from_path_returns_text_for_text_extensions() {
        for extension in FileType::TEXT_EXTENSIONS {
            let path = format!("file.{}", extension);
            let result = FileType::from_path(&path);
            assert_eq!(
                result.unwrap(),
                FileType::Text,
                "Expected Text for .{}",
                extension
            );
        }
    }

    #[test]
    fn from_path_returns_media_for_media_extensions() {
        for extension in FileType::MEDIA_EXTENSIONS {
            let path = format!("file.{}", extension);
            let result = FileType::from_path(&path);
            assert_eq!(
                result.unwrap(),
                FileType::Media,
                "Expected Media for .{}",
                extension
            );
        }
    }

    #[test]
    fn from_path_returns_anki_for_anki_extensions() {
        for extension in FileType::ANKI_EXTENSIONS {
            let path = format!("file.{}", extension);
            let result = FileType::from_path(&path);
            assert_eq!(
                result.unwrap(),
                FileType::Anki,
                "Expected Anki for .{}",
                extension
            );
        }
    }

    #[test]
    fn from_path_returns_pdf_for_pdf_extensions() {
        for extension in FileType::PDF_EXTENSIONS {
            let path = format!("document.{}", extension);
            let result = FileType::from_path(&path);
            assert_eq!(
                result.unwrap(),
                FileType::Pdf,
                "Expected Pdf for .{}",
                extension
            );
        }
    }

    #[test]
    fn from_path_returns_epub_for_epub_extensions() {
        for extension in FileType::EPUB_EXTENSIONS {
            let path = format!("novel.{}", extension);
            let result = FileType::from_path(&path);
            assert_eq!(
                result.unwrap(),
                FileType::Epub,
                "Expected Epub for .{}",
                extension
            );
        }
    }

    #[test]
    fn from_path_rejects_unsupported_extensions() {
        let result = FileType::from_path("archive.zip");
        match result {
            Err(InputError::UnsupportedFileType(extension)) => assert_eq!(extension, "zip"),
            _ => panic!("Expected UnsupportedFileType, got {:?}", result),
        }
    }

    #[test]
    fn from_path_rejects_paths_without_extensions() {
        let result = FileType::from_path("README");
        match result {
            Err(InputError::UnsupportedFileType(extension)) => assert_eq!(extension, ""),
            _ => panic!(
                "Expected UnsupportedFileType for no extension, got {:?}",
                result
            ),
        }
    }

    #[test]
    fn from_path_accepts_uppercase_extensions() {
        assert_eq!(FileType::from_path("NOTES.MD").unwrap(), FileType::Text);
        assert_eq!(FileType::from_path("audio.MP3").unwrap(), FileType::Media);
        assert_eq!(FileType::from_path("deck.APKG").unwrap(), FileType::Anki);
    }

    #[test]
    fn from_path_uses_last_extension_when_filename_has_multiple_dots() {
        let result = FileType::from_path("archive.tar.gz");
        match result {
            Err(InputError::UnsupportedFileType(extension)) => assert_eq!(extension, "gz"),
            _ => panic!("Expected UnsupportedFileType(\"gz\"), got {:?}", result),
        }
    }

    #[test]
    fn from_path_accepts_strings_and_path_types() {
        use std::path::{Path, PathBuf};

        let string_slice: &str = "test.md";
        let owned_string: String = String::from("test.md");
        let path_reference: &Path = Path::new("test.md");
        let path_buffer: PathBuf = PathBuf::from("test.md");

        assert_eq!(FileType::from_path(string_slice).unwrap(), FileType::Text);
        assert_eq!(FileType::from_path(&owned_string).unwrap(), FileType::Text);
        assert_eq!(FileType::from_path(path_reference).unwrap(), FileType::Text);
        assert_eq!(FileType::from_path(&path_buffer).unwrap(), FileType::Text);
        assert_eq!(FileType::from_path(path_buffer).unwrap(), FileType::Text);
    }

    #[test]
    fn is_supported_returns_true_for_implemented_file_types() {
        assert!(FileType::Text.is_supported());
    }

    #[test]
    fn is_supported_returns_false_for_unimplemented_file_types() {
        for file_type in [
            FileType::Media,
            FileType::Anki,
            FileType::Pdf,
            FileType::Epub,
        ] {
            assert!(
                !file_type.is_supported(),
                "Expected {:?} to be unsupported",
                file_type
            );
        }
    }

    #[test]
    fn is_hidden_returns_true_for_dot_prefixed_names() {
        for path in [".git", ".obsidian", ".DS_Store"] {
            assert!(is_hidden(Path::new(path)), "Expected {} to be hidden", path);
        }
    }

    #[test]
    fn is_hidden_returns_true_for_nested_hidden_paths() {
        for path in ["vault/.obsidian", "notes/sub/.env"] {
            assert!(is_hidden(Path::new(path)), "Expected {} to be hidden", path);
        }
    }

    #[test]
    fn is_hidden_returns_false_for_visible_paths() {
        for path in [
            "note.md",
            "notes/chapter1.md",
            "./notes/vocab.md",
            "vault/.obsidian/workspace.json",
        ] {
            assert!(
                !is_hidden(Path::new(path)),
                "Expected {} not to be hidden",
                path
            );
        }
    }

    #[test]
    fn is_hidden_returns_false_for_special_and_empty_paths() {
        for path in [".", "..", "/", ""] {
            assert!(
                !is_hidden(Path::new(path)),
                "Expected {} not to be hidden",
                path
            );
        }
    }

    #[test]
    fn input_error_display_formats_io_error() {
        let error = InputError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "file missing",
        ));

        assert_eq!(error.to_string(), "IO error: file missing");
    }

    #[test]
    fn input_error_display_formats_unsupported_file_type_with_extension() {
        let error = InputError::UnsupportedFileType("pdf".to_string());

        assert_eq!(error.to_string(), "unknown extension: pdf");
    }

    #[test]
    fn input_error_display_formats_missing_extension() {
        let error = InputError::UnsupportedFileType(String::new());

        assert_eq!(error.to_string(), "missing extension");
    }

    #[test]
    fn input_error_display_formats_unsupported_path() {
        let error = InputError::UnsupportedPath(PathBuf::from("link.md"));

        assert_eq!(error.to_string(), "unsupported path: link.md");
    }

    #[test]
    fn input_error_source_returns_some_only_for_io_variant() {
        let io_error = InputError::Io(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "access denied",
        ));
        let file_type_error = InputError::UnsupportedFileType("pdf".to_string());
        let path_error = InputError::UnsupportedPath(PathBuf::from("link.md"));

        let source = io_error
            .source()
            .expect("Expected Some source for Io error");
        assert_eq!(source.to_string(), "access denied");
        assert!(file_type_error.source().is_none());
        assert!(path_error.source().is_none());
    }
}
