use std::{
    fs,
    path::{Path, PathBuf},
};

use jadoo_core::{Artifact, Capability, ToolDescriptor, ToolEffect};

use crate::registry::{Tool, ToolError, ToolInput, ToolOutput};

/// Searches filenames beneath one caller-selected directory.
///
/// This first adapter intentionally searches filenames only. It does not inspect
/// image pixels or document contents, follow symbolic links, or leave the root.
#[derive(Debug, Default, Clone, Copy)]
pub struct LocalFileSearch;

impl Tool for LocalFileSearch {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            id: "files.search".to_owned(),
            required_capabilities: vec![Capability::ReadFiles],
            effect: ToolEffect::ReadOnly,
        }
    }

    fn execute(&self, input: &ToolInput) -> Result<ToolOutput, ToolError> {
        let query = input.query.trim().to_lowercase();
        if query.is_empty() {
            return Err(ToolError::InvalidInput(
                "search query must not be empty".to_owned(),
            ));
        }
        if input.max_results == 0 || input.max_results > 100 {
            return Err(ToolError::InvalidInput(
                "max_results must be between 1 and 100".to_owned(),
            ));
        }

        let root = input
            .root
            .canonicalize()
            .map_err(|error| ToolError::Io(error.to_string()))?;
        if !root.is_dir() {
            return Err(ToolError::InvalidInput(
                "search root must be a directory".to_owned(),
            ));
        }

        let mut pending = vec![root];
        let mut artifacts = Vec::new();

        while let Some(directory) = pending.pop() {
            let entries = fs::read_dir(&directory)
                .map_err(|error| ToolError::Io(error.to_string()))?;

            for entry in entries {
                let entry = entry.map_err(|error| ToolError::Io(error.to_string()))?;
                let file_type = entry
                    .file_type()
                    .map_err(|error| ToolError::Io(error.to_string()))?;

                // Never follow symlinks: they could escape the selected search root.
                if file_type.is_symlink() {
                    continue;
                }

                let path = entry.path();
                if file_type.is_dir() {
                    pending.push(path);
                    continue;
                }
                if !file_type.is_file() {
                    continue;
                }

                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.to_lowercase().contains(&query) {
                    continue;
                }

                let location = path.to_string_lossy().into_owned();
                artifacts.push(Artifact {
                    media_type: media_type(&path),
                    name,
                    location,
                });

                if artifacts.len() >= input.max_results {
                    break;
                }
            }

            if artifacts.len() >= input.max_results {
                break;
            }
        }

        let count = artifacts.len();
        Ok(ToolOutput {
            message: format!("Found {count} matching file(s)."),
            artifacts,
        })
    }
}

fn media_type(path: &Path) -> Option<String> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    let media_type = match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "pdf" => "application/pdf",
        "txt" | "md" => "text/plain",
        "doc" | "docx" => "application/msword",
        "xls" | "xlsx" => "application/vnd.ms-excel",
        _ => return None,
    };
    Some(media_type.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Tool, ToolInput};
    use std::{
        fs,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "jadoo-file-search-{}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(path.join("nested")).unwrap();
            fs::write(path.join("nested").join("JohnSmile.png"), b"image").unwrap();
            fs::write(path.join("notes.txt"), b"notes").unwrap();
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn input(root: &Path) -> ToolInput {
        ToolInput {
            query: "johnsmile".to_owned(),
            root: root.to_path_buf(),
            max_results: 10,
        }
    }

    #[test]
    fn finds_real_files_recursively_and_returns_actual_paths() {
        let directory = TestDirectory::new();
        let result = LocalFileSearch.execute(&input(&directory.0)).unwrap();

        assert_eq!(result.artifacts.len(), 1);
        assert_eq!(result.artifacts[0].name, "JohnSmile.png");
        assert_eq!(
            Path::new(&result.artifacts[0].location),
            directory.0.join("nested").join("JohnSmile.png")
        );
        assert_eq!(
            result.artifacts[0].media_type.as_deref(),
            Some("image/png")
        );
    }

    #[test]
    fn rejects_empty_query_and_invalid_result_limit() {
        let directory = TestDirectory::new();
        let mut request = input(&directory.0);
        request.query = "  ".to_owned();
        assert!(matches!(
            LocalFileSearch.execute(&request),
            Err(ToolError::InvalidInput(_))
        ));

        request.query = "john".to_owned();
        request.max_results = 101;
        assert!(matches!(
            LocalFileSearch.execute(&request),
            Err(ToolError::InvalidInput(_))
        ));
    }
}
