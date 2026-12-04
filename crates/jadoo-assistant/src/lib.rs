//! Minimal request orchestration for JADOO.
//!
//! This milestone provides a deterministic, testable text-to-tool path. It is
//! intentionally not represented as an LLM: model inference remains a separate
//! replaceable component.

mod memory;

pub use memory::{Memory, MemoryStore};

use std::path::PathBuf;

use jadoo_core::{AssistantRequest, AssistantResponse, PermissionSet, ResponseStatus};
use jadoo_tools::{LocalFileSearch, ToolInput, ToolRegistry, ToolRun};

/// A supported, normalized user intent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    SearchFiles { query: String },
    Unsupported,
}

/// Converts common file-search phrasing into a constrained intent.
///
/// The parser does not execute model output or accept tool IDs from the user.
/// It only recognizes a small, explicit set of file-search prefixes.
pub fn understand_text(text: &str) -> Intent {
    let mut normalized = text.trim();
    if normalized.to_ascii_lowercase().starts_with("hey jadoo, ") {
        normalized = &normalized[11..];
    }
    let lower = normalized.to_ascii_lowercase();

    let prefixes = [
        "find the file ",
        "find file ",
        "find ",
        "search for ",
        "search ",
        "locate ",
        "show me ",
    ];

    for prefix in prefixes {
        if lower.starts_with(prefix) {
            let query = normalized[prefix.len()..]
                .trim()
                .trim_matches(|character| character == '"' || character == '\'')
                .trim();
            if !query.is_empty() {
                return Intent::SearchFiles {
                    query: query.to_owned(),
                };
            }
        }
    }

    Intent::Unsupported
}

/// Executes supported intents through the permission-aware tool registry.
pub struct AssistantRuntime {
    registry: ToolRegistry,
    permissions: PermissionSet,
    search_root: PathBuf,
    max_results: usize,
}

impl AssistantRuntime {
    /// Creates a runtime with one explicitly scoped search root.
    pub fn new(
        search_root: PathBuf,
        permissions: PermissionSet,
        max_results: usize,
    ) -> Result<Self, String> {
        if !(1..=100).contains(&max_results) {
            return Err("max_results must be between 1 and 100".to_owned());
        }

        let mut registry = ToolRegistry::new();
        registry
            .register(LocalFileSearch)
            .map_err(|error| format!("failed to register built-in tools: {error:?}"))?;

        Ok(Self {
            registry,
            permissions,
            search_root,
            max_results,
        })
    }

    /// Handles one request and returns only tool-verified artifacts.
    pub fn handle(&self, request: &AssistantRequest, confirmed: bool) -> AssistantResponse {
        let intent = understand_text(&request.text);
        match intent {
            Intent::Unsupported => AssistantResponse {
                request_id: request.id.clone(),
                message: "I can't handle that request yet. Try asking me to find a file by name."
                    .to_owned(),
                status: ResponseStatus::NeedsClarification,
                artifacts: Vec::new(),
            },
            Intent::SearchFiles { query } => {
                let input = ToolInput {
                    query,
                    root: self.search_root.clone(),
                    max_results: self.max_results,
                };

                match self
                    .registry
                    .execute("files.search", &input, &self.permissions, confirmed)
                {
                    Ok(ToolRun::Completed(output)) => AssistantResponse {
                        request_id: request.id.clone(),
                        message: output.message,
                        status: ResponseStatus::Completed,
                        artifacts: output.artifacts,
                    },
                    Ok(ToolRun::RequiresConfirmation) => AssistantResponse {
                        request_id: request.id.clone(),
                        message: "This action requires your confirmation.".to_owned(),
                        status: ResponseStatus::AwaitingApproval,
                        artifacts: Vec::new(),
                    },
                    Err(error) => AssistantResponse {
                        request_id: request.id.clone(),
                        message: format!("I couldn't search those files: {error:?}"),
                        status: ResponseStatus::Failed,
                        artifacts: Vec::new(),
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jadoo_core::{Capability, InputSource};
    use std::{
        fs,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("jadoo-assistant-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("JohnSmile.png"), b"test image").unwrap();
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn recognizes_supported_file_search_phrases() {
        assert_eq!(
            understand_text("Hey Jadoo, find John's awkward smile"),
            Intent::SearchFiles {
                query: "John's awkward smile".to_owned()
            }
        );
        assert_eq!(
            understand_text("search for invoice"),
            Intent::SearchFiles {
                query: "invoice".to_owned()
            }
        );
    }

    #[test]
    fn rejects_unrecognized_requests_without_running_tools() {
        assert_eq!(understand_text("What is the weather?"), Intent::Unsupported);
    }

    #[test]
    fn returns_real_file_artifacts_for_a_supported_request() {
        let directory = TestDirectory::new();
        let runtime = AssistantRuntime::new(
            directory.0.clone(),
            PermissionSet::new([Capability::ReadFiles]),
            10,
        )
        .unwrap();
        let request = AssistantRequest {
            id: "request-1".to_owned(),
            text: "find JohnSmile".to_owned(),
            source: InputSource::Text,
        };

        let response = runtime.handle(&request, false);
        assert_eq!(response.status, ResponseStatus::Completed);
        assert_eq!(response.artifacts.len(), 1);
        assert_eq!(response.artifacts[0].name, "JohnSmile.png");
        assert_eq!(
            response.artifacts[0].location,
            directory
                .0
                .join("JohnSmile.png")
                .to_string_lossy()
                .into_owned()
        );
    }

    #[test]
    fn missing_permissions_fail_closed() {
        let directory = TestDirectory::new();
        let runtime =
            AssistantRuntime::new(directory.0.clone(), PermissionSet::default(), 10).unwrap();
        let request = AssistantRequest {
            id: "request-2".to_owned(),
            text: "find JohnSmile".to_owned(),
            source: InputSource::Text,
        };

        let response = runtime.handle(&request, false);
        assert_eq!(response.status, ResponseStatus::Failed);
        assert!(response.artifacts.is_empty());
    }
}
