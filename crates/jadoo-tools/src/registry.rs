use std::collections::{BTreeMap, btree_map::Entry};

use jadoo_core::{
    Artifact, AuthorizationDecision, AuthorizationError, PermissionSet, ToolDescriptor,
    authorize_tool,
};

/// Validated, tool-specific input supplied by the orchestrator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolInput {
    /// Search phrase or other tool-specific query.
    pub query: String,
    /// Explicit filesystem boundary for tools that inspect local files.
    pub root: std::path::PathBuf,
    /// Upper bound requested by the caller. Tools must enforce their own limits.
    pub max_results: usize,
}

/// Verified output returned by a tool adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolOutput {
    pub message: String,
    pub artifacts: Vec<Artifact>,
}

/// A tool adapter. Implementations must validate all input and avoid shell execution.
pub trait Tool: Send + Sync {
    fn descriptor(&self) -> ToolDescriptor;
    fn execute(&self, input: &ToolInput) -> Result<ToolOutput, ToolError>;
}

/// Failure to register, authorize, validate, or execute a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolError {
    DuplicateTool(String),
    UnknownTool(String),
    Authorization(AuthorizationError),
    InvalidInput(String),
    Io(String),
}

/// Outcome of dispatch. A mutating tool is not executed until confirmation is supplied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolRun {
    Completed(ToolOutput),
    RequiresConfirmation,
}

/// Registry of explicitly installed tool adapters.
#[derive(Default)]
pub struct ToolRegistry {
    tools: BTreeMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, tool: impl Tool + 'static) -> Result<(), ToolError> {
        let descriptor = tool.descriptor();
        match self.tools.entry(descriptor.id.clone()) {
            Entry::Vacant(entry) => {
                entry.insert(Box::new(tool));
                Ok(())
            }
            Entry::Occupied(_) => Err(ToolError::DuplicateTool(descriptor.id)),
        }
    }

    #[must_use]
    pub fn descriptors(&self) -> Vec<ToolDescriptor> {
        self.tools.values().map(|tool| tool.descriptor()).collect()
    }

    pub fn execute(
        &self,
        tool_id: &str,
        input: &ToolInput,
        permissions: &PermissionSet,
        user_confirmed: bool,
    ) -> Result<ToolRun, ToolError> {
        let tool = self
            .tools
            .get(tool_id)
            .ok_or_else(|| ToolError::UnknownTool(tool_id.to_owned()))?;
        let descriptor = tool.descriptor();

        match authorize_tool(&descriptor, permissions, user_confirmed)
            .map_err(ToolError::Authorization)?
        {
            AuthorizationDecision::RequiresConfirmation => Ok(ToolRun::RequiresConfirmation),
            AuthorizationDecision::Allowed => tool.execute(input).map(ToolRun::Completed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jadoo_core::{Capability, ToolEffect};

    struct TestTool;

    impl Tool for TestTool {
        fn descriptor(&self) -> ToolDescriptor {
            ToolDescriptor {
                id: "test.read".to_owned(),
                required_capabilities: vec![Capability::ReadFiles],
                effect: ToolEffect::ReadOnly,
            }
        }

        fn execute(&self, _input: &ToolInput) -> Result<ToolOutput, ToolError> {
            Ok(ToolOutput {
                message: "executed".to_owned(),
                artifacts: Vec::new(),
            })
        }
    }

    fn input() -> ToolInput {
        ToolInput {
            query: "report".to_owned(),
            root: ".".into(),
            max_results: 10,
        }
    }

    #[test]
    fn dispatches_registered_tool_after_authorization() {
        let mut registry = ToolRegistry::new();
        registry.register(TestTool).unwrap();
        let permissions = PermissionSet::new([Capability::ReadFiles]);

        assert!(matches!(
            registry.execute("test.read", &input(), &permissions, false),
            Ok(ToolRun::Completed(_))
        ));
    }

    #[test]
    fn refuses_missing_capability_before_execution() {
        let mut registry = ToolRegistry::new();
        registry.register(TestTool).unwrap();

        assert_eq!(
            registry.execute("test.read", &input(), &PermissionSet::default(), false),
            Err(ToolError::Authorization(
                AuthorizationError::MissingCapability(Capability::ReadFiles)
            ))
        );
    }

    #[test]
    fn rejects_duplicate_tool_ids() {
        let mut registry = ToolRegistry::new();
        registry.register(TestTool).unwrap();
        assert_eq!(
            registry.register(TestTool),
            Err(ToolError::DuplicateTool("test.read".to_owned()))
        );
    }

    #[test]
    fn rejects_unknown_tool_ids() {
        let registry = ToolRegistry::new();
        assert_eq!(
            registry.execute("missing", &input(), &PermissionSet::default(), false),
            Err(ToolError::UnknownTool("missing".to_owned()))
        );
    }
}
