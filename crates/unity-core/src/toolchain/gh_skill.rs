//! GitHub CLI agent-skill commands used by the Skills screen.
//!
//! Every invocation goes through `CommandSpec` argv (never a shell), with gh's
//! prompts and update notifier disabled. The commands are preview CLI surface,
//! so list parsing is permissive and token validation happens before argv.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::identity::ToolCli;
use crate::errors::UnityError;
use crate::models::GhSkill;
use crate::runner::{run_raw_spec, CommandSpec};
use crate::versions::{
    validate_gh_skill_agent, validate_gh_skill_token, validate_gh_skill_version,
    validate_github_repository,
};

const LIST_TIMEOUT: Duration = Duration::from_secs(20);
const LIST_FIELDS: &str = "skillName,sourceURL,scope,pinned,path,version,agentHosts";

/// Every `--agent` value documented by `gh skill install --help` (gh 2.107),
/// with `universal` first because it targets the cross-agent `.agents/skills`
/// folder.
pub const SUPPORTED_AGENTS: &[&str] = &[
    "universal",
    "github-copilot",
    "claude-code",
    "cursor",
    "codex",
    "gemini-cli",
    "antigravity",
    "antigravity-cli",
    "antigravity2.0",
    "adal",
    "amp",
    "augment",
    "bob",
    "cline",
    "codebuddy",
    "command-code",
    "continue",
    "cortex",
    "crush",
    "deepagents",
    "devin",
    "droid",
    "firebender",
    "goose",
    "grok",
    "iflow-cli",
    "junie",
    "kilo",
    "kimi-cli",
    "kiro-cli",
    "kode",
    "mcpjam",
    "mistral-vibe",
    "mux",
    "neovate",
    "openclaw",
    "opencode",
    "openhands",
    "pi",
    "pochi",
    "qoder",
    "qwen-code",
    "replit",
    "roo",
    "trae",
    "trae-cn",
    "warp",
    "wp-studio",
    "zencoder",
];

pub fn supported_agents() -> Vec<String> {
    SUPPORTED_AGENTS
        .iter()
        .map(|agent| (*agent).to_string())
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GhSkillScope {
    #[default]
    Project,
    User,
}

impl GhSkillScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::User => "user",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GhSkillInstallOptions {
    pub repository: String,
    pub skill: Option<String>,
    pub version: Option<String>,
    pub agent: Option<String>,
    pub scope: GhSkillScope,
    pub all: bool,
    pub force: bool,
}

/// Where a migration/install-to-agent copies a skill from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GhSkillMigrationSource {
    Repository {
        repository: String,
        skill: String,
        version: Option<String>,
        pinned: bool,
    },
    LocalDirectory {
        path: PathBuf,
        skill: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GhSkillMigrationOptions {
    pub source: GhSkillMigrationSource,
    pub agent: Option<String>,
    pub scope: GhSkillScope,
    pub force: bool,
}

/// Builds the exact `gh skill install` argv for migrating/copying a skill to
/// another agent or scope, after validating every token and local directory.
pub fn migration_args(options: &GhSkillMigrationOptions) -> Result<Vec<String>, UnityError> {
    let mut args = vec!["skill".to_string(), "install".to_string()];
    match &options.source {
        GhSkillMigrationSource::Repository {
            repository,
            skill,
            version,
            pinned,
        } => {
            let repository = validate_github_repository(repository)?;
            let skill = validate_gh_skill_token(skill)?
                .ok_or_else(|| UnityError::invalid_input("Enter a skill name."))?;
            let version = validate_gh_skill_version(version.as_deref().unwrap_or_default())?;
            args.push(repository);
            match version {
                Some(version) if *pinned => {
                    args.push(skill);
                    args.extend(["--pin".to_string(), version]);
                }
                Some(version) => args.push(format!("{skill}@{version}")),
                None => args.push(skill),
            }
        }
        GhSkillMigrationSource::LocalDirectory { path, skill } => {
            let skill = validate_gh_skill_token(skill)?
                .ok_or_else(|| UnityError::invalid_input("Enter a skill name."))?;
            if !path.is_absolute() || !path.is_dir() || !path.join("SKILL.md").is_file() {
                return Err(UnityError::invalid_input(format!(
                    "`{}` is not a skill directory with a SKILL.md file.",
                    path.display()
                )));
            }
            args.push(path.to_string_lossy().to_string());
            args.push(skill);
            args.push("--from-local".to_string());
        }
    }
    let agent = validate_gh_skill_agent(options.agent.as_deref().unwrap_or_default())?;
    if let Some(agent) = agent {
        args.extend(["--agent".to_string(), agent]);
    }
    args.extend(["--scope".to_string(), options.scope.as_str().to_string()]);
    if options.force {
        args.push("--force".to_string());
    }
    Ok(args)
}

pub fn migration_spec(
    cli: &ToolCli,
    options: &GhSkillMigrationOptions,
    cwd: Option<&Path>,
) -> Result<CommandSpec, UnityError> {
    build_spec(cli, migration_args(options)?, cwd)
}

#[cfg(test)]
pub(crate) fn migration_spec_at(
    program: &Path,
    options: &GhSkillMigrationOptions,
    cwd: Option<&Path>,
) -> Result<CommandSpec, UnityError> {
    Ok(build_spec_at(program, migration_args(options)?, cwd))
}

/// Builds the exact `gh skill install` argv after validating every token.
pub fn install_args(options: &GhSkillInstallOptions) -> Result<Vec<String>, UnityError> {
    let repository = validate_github_repository(&options.repository)?;
    let skill = validate_gh_skill_token(options.skill.as_deref().unwrap_or_default())?;
    if !options.all && skill.is_none() {
        return Err(UnityError::invalid_input(
            "Enter a skill name or choose to install all skills.",
        ));
    }
    let version = validate_gh_skill_version(options.version.as_deref().unwrap_or_default())?;
    let agent = validate_gh_skill_agent(options.agent.as_deref().unwrap_or_default())?;

    let mut args = vec!["skill".to_string(), "install".to_string(), repository];
    if let Some(skill) = skill {
        args.push(skill);
    }
    if let Some(version) = version {
        args.extend(["--pin".to_string(), version]);
    }
    if let Some(agent) = agent {
        args.extend(["--agent".to_string(), agent]);
    }
    if options.all {
        args.push("--all".to_string());
    }
    args.extend(["--scope".to_string(), options.scope.as_str().to_string()]);
    if options.force {
        args.push("--force".to_string());
    }
    Ok(args)
}

/// Builds the exact `gh skill update` argv.
pub fn update_args(dry_run: bool, force: bool) -> Vec<String> {
    let mut args = vec![
        "skill".to_string(),
        "update".to_string(),
        "--all".to_string(),
    ];
    if dry_run {
        args.push("--dry-run".to_string());
    }
    if force {
        args.push("--force".to_string());
    }
    args
}

pub fn install_spec(
    cli: &ToolCli,
    options: &GhSkillInstallOptions,
    cwd: Option<&Path>,
) -> Result<CommandSpec, UnityError> {
    build_spec(cli, install_args(options)?, cwd)
}

pub fn update_spec(
    cli: &ToolCli,
    dry_run: bool,
    force: bool,
    cwd: Option<&Path>,
) -> Result<CommandSpec, UnityError> {
    build_spec(cli, update_args(dry_run, force), cwd)
}

/// The exact `gh skill list` argv for an optional scope filter.
pub fn list_args(scope: Option<GhSkillScope>) -> Vec<String> {
    let mut args = vec!["skill".to_string(), "list".to_string()];
    if let Some(scope) = scope {
        args.extend(["--scope".to_string(), scope.as_str().to_string()]);
    }
    args.extend(["--json".to_string(), LIST_FIELDS.to_string()]);
    args
}

/// Reads installed skills, optionally restricted to one scope and working
/// directory (project scope resolves relative to the cwd's Git root).
pub fn list_scoped(
    cli: &ToolCli,
    scope: Option<GhSkillScope>,
    cwd: Option<&Path>,
) -> Result<Vec<GhSkill>, UnityError> {
    let args = list_args(scope);
    let spec = build_spec(cli, args, cwd)?;
    let output = run_raw_spec(&spec, LIST_TIMEOUT)?;
    if output.exit_code != Some(0) {
        let detail = if !output.stderr.trim().is_empty() {
            output.stderr.trim().to_string()
        } else {
            match output.exit_code {
                Some(exit_code) => {
                    format!("The command exited with code {exit_code} and wrote no error text.")
                }
                None => "The command was stopped before it reported a status.".to_string(),
            }
        };
        let mut error =
            UnityError::new("GH_SKILL_LIST_FAILED", "The GitHub CLI skill list failed.")
                .with_detail(detail);
        error.exit_code = output.exit_code;
        return Err(error);
    }
    parse_skill_list(&output.stdout)
}

/// Reads every installed skill `gh skill list` reports.
pub fn list(cli: &ToolCli, cwd: Option<&Path>) -> Result<Vec<GhSkill>, UnityError> {
    list_scoped(cli, None, cwd)
}

fn parse_skill_list(stdout: &str) -> Result<Vec<GhSkill>, UnityError> {
    serde_json::from_str(stdout.trim()).map_err(|error| {
        UnityError::new(
            "UNEXPECTED_OUTPUT",
            "The GitHub CLI skill list returned JSON the app could not read.",
        )
        .with_detail(error.to_string())
    })
}

/// Normalizes a GitHub repository source URL to `owner/repo`.
pub fn github_repo_from_source_url(url: &str) -> Option<String> {
    let trimmed = url.trim().trim_end_matches('/');
    let rest = if let Some(rest) = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("http://github.com/"))
    {
        rest
    } else {
        trimmed.strip_prefix("git@github.com:")?
    };
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    validate_github_repository(rest).ok()
}

fn build_spec(
    cli: &ToolCli,
    args: Vec<String>,
    cwd: Option<&Path>,
) -> Result<CommandSpec, UnityError> {
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let spec = cli.spec(&refs).map_err(|error| {
        if error.code == "CLI_NOT_FOUND" {
            error.with_detail(
                "Install the GitHub CLI (`gh`) and make sure it is on PATH; the Skills screen drives the preview `gh skill` commands.",
            )
        } else {
            error
        }
    })?;
    Ok(build_spec_at(&spec.program, args, cwd))
}

fn build_spec_at(program: &Path, args: Vec<String>, cwd: Option<&Path>) -> CommandSpec {
    let mut spec = CommandSpec::new(program.to_path_buf(), args)
        .with_env("NO_COLOR", "1")
        .with_env("GH_PROMPT_DISABLED", "1")
        .with_env("GH_NO_UPDATE_NOTIFIER", "1");
    if let Some(cwd) = cwd {
        spec = spec.with_cwd(cwd);
    }
    spec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list_json_with_unknown_fields_and_defaults() {
        let skill = parse_skill_list(
            r#"[
                {
                    "skillName": "gh",
                    "sourceURL": "https://github.com/cli/cli",
                    "scope": "user",
                    "pinned": false,
                    "path": "/home/ada/.agents/skills/gh",
                    "version": "v2.106.1",
                    "agentHosts": ["codex", "opencode"],
                    "extraField": 1
                },
                {}
            ]"#,
        )
        .expect("valid list");

        assert_eq!(skill.len(), 2);
        assert_eq!(skill[0].skill_name, "gh");
        assert_eq!(skill[0].source_url, "https://github.com/cli/cli");
        assert_eq!(skill[0].scope, "user");
        assert!(!skill[0].pinned);
        assert_eq!(skill[0].path, "/home/ada/.agents/skills/gh");
        assert_eq!(skill[0].version, "v2.106.1");
        assert_eq!(skill[0].agent_hosts, ["codex", "opencode"]);
        assert_eq!(
            skill[0].extra.get("extraField"),
            Some(&serde_json::json!(1))
        );

        assert_eq!(skill[1], GhSkill::default());
    }

    #[test]
    fn unreadable_list_json_is_an_unexpected_output_error() {
        let error = parse_skill_list("not json").expect_err("invalid JSON must fail");
        assert_eq!(error.code, "UNEXPECTED_OUTPUT");
    }

    #[test]
    fn install_argv_is_exact_and_validates_tokens() {
        let options = GhSkillInstallOptions {
            repository: "cli/cli".to_string(),
            skill: Some("gh".to_string()),
            version: Some("v2.106.1".to_string()),
            agent: Some("opencode".to_string()),
            scope: GhSkillScope::User,
            all: false,
            force: false,
        };
        assert_eq!(
            install_args(&options).expect("valid args"),
            vec![
                "skill".to_string(),
                "install".to_string(),
                "cli/cli".to_string(),
                "gh".to_string(),
                "--pin".to_string(),
                "v2.106.1".to_string(),
                "--agent".to_string(),
                "opencode".to_string(),
                "--scope".to_string(),
                "user".to_string(),
            ]
        );

        let all = GhSkillInstallOptions {
            repository: "cli/cli".to_string(),
            skill: None,
            version: None,
            agent: None,
            scope: GhSkillScope::Project,
            all: true,
            force: false,
        };
        assert_eq!(
            install_args(&all).expect("valid all args"),
            vec![
                "skill".to_string(),
                "install".to_string(),
                "cli/cli".to_string(),
                "--all".to_string(),
                "--scope".to_string(),
                "project".to_string(),
            ]
        );

        for repository in ["--evil/repo", "owner", "owner/repo extra"] {
            let bad = GhSkillInstallOptions {
                repository: repository.to_string(),
                ..options.clone()
            };
            assert!(
                install_args(&bad).is_err(),
                "repository {repository:?} must be rejected"
            );
        }

        let bad_skill = GhSkillInstallOptions {
            skill: Some("--force".to_string()),
            ..options.clone()
        };
        assert!(install_args(&bad_skill).is_err());

        let bad_version = GhSkillInstallOptions {
            version: Some("--x".to_string()),
            ..options.clone()
        };
        assert!(install_args(&bad_version).is_err());

        let bad_agent = GhSkillInstallOptions {
            agent: Some("two words".to_string()),
            ..options.clone()
        };
        assert!(install_args(&bad_agent).is_err());

        let no_skill = GhSkillInstallOptions {
            skill: None,
            all: false,
            ..options.clone()
        };
        assert!(install_args(&no_skill).is_err());
    }

    #[test]
    fn update_argv_is_exact() {
        assert_eq!(
            update_args(false, false),
            [
                "skill".to_string(),
                "update".to_string(),
                "--all".to_string()
            ]
        );
        assert_eq!(
            update_args(true, false),
            [
                "skill".to_string(),
                "update".to_string(),
                "--all".to_string(),
                "--dry-run".to_string()
            ]
        );
        assert_eq!(
            update_args(false, true),
            [
                "skill".to_string(),
                "update".to_string(),
                "--all".to_string(),
                "--force".to_string()
            ]
        );
    }

    #[test]
    fn github_source_url_normalizes_to_owner_repo() {
        for url in [
            "https://github.com/cli/cli",
            "http://github.com/cli/cli/",
            "https://github.com/cli/cli.git",
            "git@github.com:cli/cli.git",
        ] {
            assert_eq!(
                github_repo_from_source_url(url).as_deref(),
                Some("cli/cli"),
                "{url}"
            );
        }
        for url in [
            "",
            "https://gitlab.com/a/b",
            "https://github.com/only-owner",
            "https://github.com/a/b/c",
            "not a url",
        ] {
            assert_eq!(github_repo_from_source_url(url), None, "{url}");
        }
    }
    #[test]
    fn missing_gh_error_names_the_github_cli() {
        let cli = ToolCli {
            name: "unity-rust-hub-missing-gh",
        };
        let error = list(&cli, None).expect_err("missing gh must fail");
        assert_eq!(error.code, "CLI_NOT_FOUND");
        assert!(error
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("GitHub CLI")));
    }
    #[test]
    fn list_scope_args_are_exact() {
        assert_eq!(
            list_args(None),
            vec![
                "skill",
                "list",
                "--json",
                "skillName,sourceURL,scope,pinned,path,version,agentHosts",
            ]
        );
        assert_eq!(
            list_args(Some(GhSkillScope::User)),
            vec![
                "skill",
                "list",
                "--scope",
                "user",
                "--json",
                "skillName,sourceURL,scope,pinned,path,version,agentHosts",
            ]
        );
        assert_eq!(
            list_args(Some(GhSkillScope::Project)),
            vec![
                "skill",
                "list",
                "--scope",
                "project",
                "--json",
                "skillName,sourceURL,scope,pinned,path,version,agentHosts",
            ]
        );
    }

    #[test]
    fn supported_agents_puts_universal_first_and_includes_dotted_ids() {
        let agents = supported_agents();
        assert_eq!(agents.first().map(String::as_str), Some("universal"));
        for required in [
            "opencode",
            "claude-code",
            "cursor",
            "codex",
            "antigravity2.0",
        ] {
            assert!(agents.iter().any(|agent| agent == required), "{required}");
        }
        let mut unique = agents.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), agents.len());
        assert_eq!(agents[0], SUPPORTED_AGENTS[0]);
    }

    #[test]
    fn migration_argv_repository_covers_unpinned_pinned_and_force() {
        let unpinned = GhSkillMigrationOptions {
            source: GhSkillMigrationSource::Repository {
                repository: "vercel-labs/skills".to_string(),
                skill: "find-skills".to_string(),
                version: Some("v1.10.1".to_string()),
                pinned: false,
            },
            agent: Some("universal".to_string()),
            scope: GhSkillScope::User,
            force: false,
        };
        assert_eq!(
            migration_args(&unpinned).expect("unpinned argv"),
            vec![
                "skill".to_string(),
                "install".to_string(),
                "vercel-labs/skills".to_string(),
                "find-skills@v1.10.1".to_string(),
                "--agent".to_string(),
                "universal".to_string(),
                "--scope".to_string(),
                "user".to_string(),
            ]
        );
        let pinned = GhSkillMigrationOptions {
            source: GhSkillMigrationSource::Repository {
                repository: "cli/cli".to_string(),
                skill: "gh".to_string(),
                version: Some("v2.106.1".to_string()),
                pinned: true,
            },
            agent: Some("opencode".to_string()),
            scope: GhSkillScope::Project,
            force: true,
        };
        assert_eq!(
            migration_args(&pinned).expect("pinned argv"),
            vec![
                "skill".to_string(),
                "install".to_string(),
                "cli/cli".to_string(),
                "gh".to_string(),
                "--pin".to_string(),
                "v2.106.1".to_string(),
                "--agent".to_string(),
                "opencode".to_string(),
                "--scope".to_string(),
                "project".to_string(),
                "--force".to_string(),
            ]
        );
        let pinned_empty = GhSkillMigrationOptions {
            source: GhSkillMigrationSource::Repository {
                repository: "owner/repo".to_string(),
                skill: "skill".to_string(),
                version: Some("  ".to_string()),
                pinned: true,
            },
            agent: None,
            scope: GhSkillScope::User,
            force: false,
        };
        assert_eq!(
            migration_args(&pinned_empty).expect("pinned empty version"),
            vec![
                "skill".to_string(),
                "install".to_string(),
                "owner/repo".to_string(),
                "skill".to_string(),
                "--scope".to_string(),
                "user".to_string(),
            ]
        );
        for source in [
            GhSkillMigrationSource::Repository {
                repository: "--evil/repo".to_string(),
                skill: "skill".to_string(),
                version: None,
                pinned: false,
            },
            GhSkillMigrationSource::Repository {
                repository: "cli/cli".to_string(),
                skill: "--all".to_string(),
                version: None,
                pinned: false,
            },
            GhSkillMigrationSource::Repository {
                repository: "cli/cli".to_string(),
                skill: "gh".to_string(),
                version: Some("--x".to_string()),
                pinned: false,
            },
        ] {
            let options = GhSkillMigrationOptions {
                source,
                agent: Some("universal".to_string()),
                scope: GhSkillScope::User,
                force: false,
            };
            assert!(migration_args(&options).is_err());
        }
        let bad_agent = GhSkillMigrationOptions {
            source: GhSkillMigrationSource::Repository {
                repository: "cli/cli".to_string(),
                skill: "gh".to_string(),
                version: None,
                pinned: false,
            },
            agent: Some("two words".to_string()),
            scope: GhSkillScope::User,
            force: false,
        };
        assert!(migration_args(&bad_agent).is_err());
    }

    #[test]
    fn migration_argv_local_uses_from_local_and_validates_directory() {
        let root = std::env::temp_dir().join(format!(
            "unity-rust-hub-migration-test-{}",
            std::process::id()
        ));
        let skill_dir = root.join("ask-matt");
        std::fs::create_dir_all(&skill_dir).unwrap();
        std::fs::write(skill_dir.join("SKILL.md"), "# Ask Matt").unwrap();
        let options = GhSkillMigrationOptions {
            source: GhSkillMigrationSource::LocalDirectory {
                path: skill_dir.clone(),
                skill: "ask-matt".to_string(),
            },
            agent: Some("universal".to_string()),
            scope: GhSkillScope::User,
            force: true,
        };
        assert_eq!(
            migration_args(&options).expect("local argv"),
            vec![
                "skill".to_string(),
                "install".to_string(),
                skill_dir.display().to_string(),
                "ask-matt".to_string(),
                "--from-local".to_string(),
                "--agent".to_string(),
                "universal".to_string(),
                "--scope".to_string(),
                "user".to_string(),
                "--force".to_string(),
            ]
        );
        let empty_dir = root.join("empty");
        std::fs::create_dir_all(&empty_dir).unwrap();
        for path in [empty_dir, root.join("missing")] {
            let bad = GhSkillMigrationOptions {
                source: GhSkillMigrationSource::LocalDirectory {
                    path,
                    skill: "ask-matt".to_string(),
                },
                agent: None,
                scope: GhSkillScope::Project,
                force: false,
            };
            let error = migration_args(&bad).expect_err("invalid local dir");
            assert_eq!(error.code, "INVALID_INPUT");
        }
        let bad_token = GhSkillMigrationOptions {
            source: GhSkillMigrationSource::LocalDirectory {
                path: skill_dir,
                skill: "--force".to_string(),
            },
            agent: None,
            scope: GhSkillScope::User,
            force: false,
        };
        assert!(migration_args(&bad_token).is_err());
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn migration_spec_at_sets_prompt_env_and_cwd() {
        let root = std::env::temp_dir().join(format!(
            "unity-rust-hub-migration-spec-{}",
            std::process::id()
        ));
        let skill_dir = root.join("skill");
        std::fs::create_dir_all(&skill_dir).unwrap();
        std::fs::write(skill_dir.join("SKILL.md"), "# Skill").unwrap();
        let options = GhSkillMigrationOptions {
            source: GhSkillMigrationSource::LocalDirectory {
                path: skill_dir,
                skill: "skill".to_string(),
            },
            agent: Some("universal".to_string()),
            scope: GhSkillScope::Project,
            force: true,
        };
        let project = root.join("project");
        std::fs::create_dir_all(&project).unwrap();
        let spec = migration_spec_at(
            std::path::Path::new("/usr/bin/gh"),
            &options,
            Some(&project),
        )
        .expect("migration spec");
        assert_eq!(spec.program, std::path::PathBuf::from("/usr/bin/gh"));
        assert!(spec
            .args
            .starts_with(&["skill".to_string(), "install".to_string()]));
        assert!(spec.args.iter().any(|arg| arg == "--from-local"));
        assert!(spec
            .env
            .iter()
            .any(|(key, value)| key == "GH_PROMPT_DISABLED" && value == "1"));
        assert!(spec
            .env
            .iter()
            .any(|(key, value)| key == "GH_NO_UPDATE_NOTIFIER" && value == "1"));
        assert!(spec
            .env
            .iter()
            .any(|(key, value)| key == "NO_COLOR" && value == "1"));
        assert_eq!(spec.cwd.as_deref(), Some(project.as_path()));
        std::fs::remove_dir_all(root).ok();
    }
}
