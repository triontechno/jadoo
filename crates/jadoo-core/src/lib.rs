//! Stable, dependency-free contracts shared by JADOO runtime components.
//!
//! This crate deliberately does not execute operating-system actions. It defines
//! the request/response and authorization boundary that concrete tool adapters
//! must use.

use std::collections::BTreeSet;

/// Identifies where an assistant request originated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputSource {
    Text,
    Voice,
    SystemEvent,
}

/// A normalized request submitted to JADOO.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistantRequest {
    pub id: String,
    pub text: String,
    pub source: InputSource,
}

/// Lifecycle state of an assistant response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseStatus {
    Completed,
    NeedsClarification,
    AwaitingApproval,
    Failed,
}

/// A real resource returned by a tool, such as a local file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    pub name: String,
    pub location: String,
    pub media_type: Option<String>,
}

/// A response associated with the request that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistantResponse {
    pub request_id: String,
    pub message: String,
    pub status: ResponseStatus,
    pub artifacts: Vec<Artifact>,
}

/// A permission that must be granted before a tool can run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Capability {
    ReadFiles,
    WriteFiles,
    LaunchApplications,
    ReadSystemInformation,
    ChangeSystemSettings,
}

/// Describes whether a tool only observes state or changes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolEffect {
    ReadOnly,
    Mutating,
}

/// The minimum metadata required to authorize a tool invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolDescriptor {
    pub id: String,
    pub required_capabilities: Vec<Capability>,
    pub effect: ToolEffect,
}

/// Capabilities explicitly granted by the user or the host OS.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionSet {
    granted: BTreeSet<Capability>,
}

impl PermissionSet {
    #[must_use]
    pub fn new(granted: impl IntoIterator<Item = Capability>) -> Self {
        Self {
            granted: granted.into_iter().collect(),
        }
    }

    #[must_use]
    pub fn allows(&self, capability: Capability) -> bool {
        self.granted.contains(&capability)
    }
}

/// Result of checking whether a tool may execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorizationDecision {
    Allowed,
    RequiresConfirmation,
}

/// Why a tool invocation was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorizationError {
    MissingCapability(Capability),
}

/// Check a tool against granted capabilities and explicit user confirmation.
///
/// Confirmation is not a substitute for a missing capability. Mutating tools
/// require both the relevant capability and confirmation for this invocation.
pub fn authorize_tool(
    tool: &ToolDescriptor,
    permissions: &PermissionSet,
    user_confirmed: bool,
) -> Result<AuthorizationDecision, AuthorizationError> {
    for capability in &tool.required_capabilities {
        if !permissions.allows(*capability) {
            return Err(AuthorizationError::MissingCapability(*capability));
        }
    }

    if tool.effect == ToolEffect::Mutating && !user_confirmed {
        return Ok(AuthorizationDecision::RequiresConfirmation);
    }

    Ok(AuthorizationDecision::Allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file_move_tool() -> ToolDescriptor {
        ToolDescriptor {
            id: "files.move".to_owned(),
            required_capabilities: vec![Capability::ReadFiles, Capability::WriteFiles],
            effect: ToolEffect::Mutating,
        }
    }

    #[test]
    fn read_only_tool_runs_with_its_granted_capability() {
        let tool = ToolDescriptor {
            id: "files.search".to_owned(),
            required_capabilities: vec![Capability::ReadFiles],
            effect: ToolEffect::ReadOnly,
        };
        let permissions = PermissionSet::new([Capability::ReadFiles]);

        assert_eq!(
            authorize_tool(&tool, &permissions, false),
            Ok(AuthorizationDecision::Allowed)
        );
    }

    #[test]
    fn mutating_tool_requires_per_invocation_confirmation() {
        let permissions =
            PermissionSet::new([Capability::ReadFiles, Capability::WriteFiles]);

        assert_eq!(
            authorize_tool(&file_move_tool(), &permissions, false),
            Ok(AuthorizationDecision::RequiresConfirmation)
        );
        assert_eq!(
            authorize_tool(&file_move_tool(), &permissions, true),
            Ok(AuthorizationDecision::Allowed)
        );
    }

    #[test]
    fn confirmation_cannot_bypass_a_missing_capability() {
        let permissions = PermissionSet::new([Capability::ReadFiles]);

        assert_eq!(
            authorize_tool(&file_move_tool(), &permissions, true),
            Err(AuthorizationError::MissingCapability(
                Capability::WriteFiles
            ))
        );
    }
}
