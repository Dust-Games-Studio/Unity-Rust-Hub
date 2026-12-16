//! Shared state and child-process plumbing for the external toolchain.
//!
//! The Toolchain screen inspects the Unity CLI's companions (YouTrack CLI and
//! GitHub CLI) the same way it inspects Unity itself: run a documented command,
//! keep the raw text, and never guess a version or an account.

pub mod gh;
pub mod gh_skill;
pub mod github;
pub mod notes;
pub mod unity;
pub mod version;
pub mod youtrack;

mod identity;

pub use github::{ReleaseMeta, ReleaseSelection};
pub use identity::{ToolCli, ToolKind};
pub use unity::{ToolRelease, ToolReleaseSet, Toolchain};
pub use version::{compare_versions, is_newer};

use crate::errors::UnityError;
use crate::runner::CommandSpec;

/// What one tool's probe found, as a view for the Toolchain cards.
#[derive(Debug, Clone)]
pub struct ToolIdentity {
    pub kind: ToolKind,
    pub installed: bool,
    pub path: Option<String>,
    pub version: Option<String>,
    pub channel: Option<String>,
    pub detail: Option<String>,
    pub version_error: Option<UnityError>,
    pub install_path: Option<String>,
    pub platform: Option<String>,
    pub runtime: Option<String>,
    pub build_date: Option<String>,
}

/// The result of a tool's own update check.
#[derive(Debug, Clone)]
pub enum ToolUpdate {
    UpToDate {
        latest: String,
        release_url: Option<String>,
    },
    Available {
        current: String,
        latest: String,
        release_url: Option<String>,
    },
}

/// The tool's configured accounts, or the fact that there are none.
#[derive(Debug, Clone)]
pub enum ToolAuth {
    NotConfigured,
    Accounts(Vec<ToolAccount>),
}

/// One signed-in account as the tool describes it.
#[derive(Debug, Clone)]
pub struct ToolAccount {
    pub host: String,
    pub login: String,
    pub active: bool,
    pub state: AuthState,
    pub detail: Option<String>,
}

/// The account's credential state, normalised across tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthState {
    Authenticated,
    Stale,
    Expired,
    Invalid,
    NotConfigured,
}

/// How the Toolchain screen would update a tool.
///
/// `spec` is present only when the update can run as a child process; a
/// copy-only plan leaves it `None` and shows `command` instead.
#[derive(Debug, Clone)]
pub struct ToolUpdatePlan {
    pub method: String,
    pub command: String,
    pub spec: Option<CommandSpec>,
    pub note: Option<String>,
}
