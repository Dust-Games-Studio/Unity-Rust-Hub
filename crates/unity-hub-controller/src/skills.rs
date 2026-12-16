//! Pure mapping and export helpers for the Skills screen.

use std::path::Path;

use unity_core::models::GhSkill;
use unity_core::toolchain::gh_skill::github_repo_from_source_url;
use unity_core::versions::{
    validate_gh_skill_agent, validate_gh_skill_token, validate_gh_skill_version,
    validate_github_repository,
};
use unity_hub_model::{SkillExportVm, SkillRowVm, SkillScopeVm};

/// True when the skill directory lives under a `.agents/skills` folder.
pub fn is_agents_folder_path(path: &str) -> bool {
    let mut previous_agents = false;
    for component in Path::new(path).components() {
        let text = component.as_os_str().to_string_lossy();
        if previous_agents && text == "skills" {
            return true;
        }
        previous_agents = text == ".agents";
    }
    false
}

/// Maps one `gh skill list` row into the screen contract, flagging skills
/// that are not backed by a parseable GitHub repository and recommending
/// migration for agent-specific locations.
pub fn skill_row_vm(skill: &GhSkill, scope: SkillScopeVm) -> SkillRowVm {
    let repository = github_repo_from_source_url(&skill.source_url);
    let github_backed = repository.is_some();
    let warning = (!github_backed).then(|| {
        "Not installed from a GitHub repository: `gh skill update` cannot update it and the export leaves it out.".to_string()
    });
    let cross_agent = is_agents_folder_path(&skill.path);
    let migration_hint = (!cross_agent).then(|| match scope {
        SkillScopeVm::User => {
            "Agent-specific location. Recommended: migrate to `~/.agents/skills` so every compatible agent can use it.".to_string()
        }
        SkillScopeVm::Project => {
            "Agent-specific location. Recommended: migrate to `.agents/skills` in this project so every compatible agent can use it.".to_string()
        }
    });
    let name = if skill.skill_name.trim().is_empty() {
        "unknown skill".to_string()
    } else {
        skill.skill_name.clone()
    };
    SkillRowVm {
        name,
        scope: skill.scope.clone(),
        scope_kind: scope,
        version: skill.version.clone(),
        pinned: skill.pinned,
        path: skill.path.clone(),
        source_url: skill.source_url.clone(),
        repository,
        github_backed,
        agent_hosts: skill.agent_hosts.clone(),
        cross_agent,
        migration_hint,
        warning,
    }
}

/// Builds the copyable export block for every GitHub-backed installed skill.
///
/// Rows are sorted by name for a stable export. Non-GitHub rows are listed in
/// `skipped`; a pinned row without a recorded version still exports a plain
/// install and adds a warning because the pin cannot be reproduced.
pub fn export_install_commands(rows: &[SkillRowVm]) -> SkillExportVm {
    let mut sorted: Vec<&SkillRowVm> = rows.iter().collect();
    sorted.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.scope.cmp(&right.scope))
            .then_with(|| left.path.cmp(&right.path))
    });

    let mut lines = Vec::new();
    let mut skipped = Vec::new();
    let mut warnings = Vec::new();
    let mut included = 0;

    for row in sorted {
        let Some(repository) = &row.repository else {
            skipped.push(row.name.clone());
            continue;
        };
        let repository = match validate_github_repository(repository) {
            Ok(repository) => repository,
            Err(_) => {
                warnings.push(format!(
                    "`{}` is not a valid repository; skipped in export.",
                    row.name
                ));
                skipped.push(row.name.clone());
                continue;
            }
        };
        let skill_name = match validate_gh_skill_token(&row.name) {
            Ok(Some(skill_name)) => skill_name,
            _ => {
                warnings.push(format!(
                    "`{}` is not a valid skill name; skipped in export.",
                    row.name
                ));
                skipped.push(row.name.clone());
                continue;
            }
        };
        let version = row.version.trim();
        let mut skill_token = skill_name.clone();
        let mut pin = None;
        if row.pinned {
            if version.is_empty() {
                warnings.push(format!(
                    "`{}` is pinned without a recorded version; the export installs the latest version.",
                    row.name
                ));
            } else {
                if validate_gh_skill_version(version).is_err() {
                    warnings.push(format!(
                        "`{}` has an invalid version; skipped in export.",
                        row.name
                    ));
                    skipped.push(row.name.clone());
                    continue;
                }
                pin = Some(version);
            }
        } else if !version.is_empty() {
            if validate_gh_skill_version(version).is_err() {
                warnings.push(format!(
                    "`{}` has an invalid version; skipped in export.",
                    row.name
                ));
                skipped.push(row.name.clone());
                continue;
            }
            skill_token = format!("{skill_name}@{version}");
        }

        let mut line = format!(
            "gh skill install {} {}",
            shell_quote_token(&repository),
            shell_quote_token(&skill_token)
        );
        if let Some(pin) = pin {
            line.push_str(" --pin ");
            line.push_str(&shell_quote_token(pin));
        }
        let scope = row.scope.trim();
        if !scope.is_empty() {
            line.push_str(" --scope ");
            line.push_str(&shell_quote_token(scope));
        }
        let agent = row
            .agent_hosts
            .iter()
            .map(|host| host.trim())
            .filter(|host| !host.is_empty())
            .min();
        if let Some(agent) = agent {
            match validate_gh_skill_agent(agent) {
                Ok(Some(agent)) => {
                    line.push_str(" --agent ");
                    line.push_str(&shell_quote_token(&agent));
                }
                Ok(None) => {}
                Err(_) => warnings.push(format!(
                    "`{}` has an invalid agent host; the agent flag was omitted.",
                    row.name
                )),
            }
        }
        lines.push(line);
        included += 1;
    }

    SkillExportVm {
        command: lines.join("\n"),
        included,
        skipped,
        warnings,
    }
}

/// Shell-quotes one token for the copyable export block.
pub fn shell_quote_token(token: &str) -> String {
    let safe = !token.is_empty()
        && !token.starts_with('-')
        && token.chars().all(|ch| {
            ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '/' | '@' | ':' | '+' | '-')
        });
    if safe {
        token.to_string()
    } else {
        format!("'{}'", token.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unity_core::models::GhSkill;
    use unity_hub_model::SkillRowVm;

    fn row(skill: &GhSkill) -> SkillRowVm {
        let scope = if skill.scope == "project" {
            SkillScopeVm::Project
        } else {
            SkillScopeVm::User
        };
        skill_row_vm(skill, scope)
    }

    fn gh_skill(
        name: &str,
        source: &str,
        scope: &str,
        version: &str,
        pinned: bool,
        agents: &[&str],
    ) -> GhSkill {
        GhSkill {
            skill_name: name.to_string(),
            source_url: source.to_string(),
            scope: scope.to_string(),
            version: version.to_string(),
            pinned,
            agent_hosts: agents.iter().map(|agent| (*agent).to_string()).collect(),
            ..GhSkill::default()
        }
    }

    #[test]
    fn skill_row_vm_flags_missing_github_source() {
        let local = row(&gh_skill(
            "local-skill",
            "",
            "user",
            "",
            false,
            &["opencode"],
        ));
        assert!(!local.github_backed);
        assert!(local.repository.is_none());
        assert!(local
            .warning
            .as_deref()
            .is_some_and(|warning| warning.contains("GitHub")));

        let github = row(&gh_skill(
            "gh",
            "https://github.com/cli/cli",
            "user",
            "v2.106.1",
            false,
            &["codex"],
        ));
        assert!(github.github_backed);
        assert_eq!(github.repository.as_deref(), Some("cli/cli"));
        assert!(github.warning.is_none());
    }

    #[test]
    fn export_install_commands_sorted_and_skips_non_github() {
        let rows = vec![
            row(&gh_skill(
                "zeta",
                "https://github.com/vercel-labs/skills",
                "user",
                "v1.10.1",
                false,
                &["warp", "codex"],
            )),
            row(&gh_skill(
                "gh",
                "https://github.com/cli/cli",
                "project",
                "v2.106.1",
                true,
                &["opencode"],
            )),
            row(&gh_skill("local", "", "user", "", false, &[])),
            row(&gh_skill(
                "pinned-no-version",
                "https://github.com/owner/repo",
                "user",
                "",
                true,
                &[],
            )),
        ];

        let export = export_install_commands(&rows);
        assert_eq!(export.included, 3);
        assert_eq!(export.skipped, vec!["local".to_string()]);
        assert_eq!(export.warnings.len(), 1);
        assert!(export.warnings[0].contains("pinned-no-version"));
        assert_eq!(
            export.command,
            "gh skill install cli/cli gh --pin v2.106.1 --scope project --agent opencode\ngh skill install owner/repo pinned-no-version --scope user\ngh skill install vercel-labs/skills zeta@v1.10.1 --scope user --agent codex"
        );

        let empty: Vec<SkillRowVm> = vec![row(&gh_skill("local", "", "user", "", false, &[]))];
        let empty_export = export_install_commands(&empty);
        assert_eq!(empty_export.included, 0);
        assert!(empty_export.command.is_empty());
        assert_eq!(empty_export.skipped, vec!["local".to_string()]);
    }

    #[test]
    fn shell_quote_token_quotes_shell_metacharacters() {
        assert_eq!(shell_quote_token("v1.0.0"), "v1.0.0");
        assert_eq!(shell_quote_token("owner/repo"), "owner/repo");
        assert_eq!(shell_quote_token("two words"), "'two words'");
        assert_eq!(shell_quote_token("it's"), "'it'\\''s'");
        assert_eq!(shell_quote_token(""), "''");
    }
    #[test]
    fn export_skips_invalid_names_and_option_like_tokens() {
        let mut option_like = row(&gh_skill(
            "--all",
            "https://github.com/cli/cli",
            "user",
            "",
            false,
            &["opencode"],
        ));
        option_like.repository = Some("cli/cli".to_string());
        option_like.github_backed = true;
        let mut missing_name = row(&gh_skill(
            "",
            "https://github.com/cli/cli",
            "user",
            "",
            false,
            &["opencode"],
        ));
        missing_name.repository = Some("cli/cli".to_string());
        missing_name.github_backed = true;

        let export = export_install_commands(&[option_like, missing_name]);
        assert_eq!(export.included, 0);
        assert!(export.command.is_empty());
        assert!(export.skipped.iter().any(|name| name == "--all"));
        assert!(export.skipped.iter().any(|name| name == "unknown skill"));
        assert_eq!(export.warnings.len(), 2);
        assert!(export
            .warnings
            .iter()
            .all(|warning| warning.contains("skipped")));
    }

    #[test]
    fn shell_quote_token_quotes_leading_dash() {
        assert_eq!(shell_quote_token("--all"), "'--all'");
        assert_eq!(shell_quote_token("-x"), "'-x'");
    }
    #[test]
    fn is_agents_folder_path_matches_only_agents_skills() {
        assert!(is_agents_folder_path("/home/a/.agents/skills/foo"));
        assert!(is_agents_folder_path("/repo/.agents/skills/foo"));
        assert!(!is_agents_folder_path(
            "/home/a/.config/opencode/skills/foo"
        ));
        assert!(!is_agents_folder_path("/home/a/.claude/skills/foo"));
    }

    #[test]
    fn skill_row_vm_marks_scope_cross_agent_and_recommendation() {
        let user_open = skill_row_vm(
            &gh_skill(
                "ask-matt",
                "https://github.com/owner/repo",
                "user",
                "",
                false,
                &["opencode"],
            ),
            unity_hub_model::SkillScopeVm::User,
        );
        assert_eq!(user_open.scope_kind, unity_hub_model::SkillScopeVm::User);
        assert!(!user_open.cross_agent);
        assert!(user_open
            .migration_hint
            .as_deref()
            .is_some_and(|hint| hint.contains("~/.agents/skills")));

        let mut project_cross_skill = gh_skill(
            "foo",
            "https://github.com/owner/repo",
            "project",
            "",
            false,
            &["universal"],
        );
        project_cross_skill.path = "/repo/.agents/skills/foo".to_string();
        let project_cross =
            skill_row_vm(&project_cross_skill, unity_hub_model::SkillScopeVm::Project);
        assert!(project_cross.cross_agent);
        assert!(project_cross.migration_hint.is_none());

        let mut project_agent = gh_skill(
            "foo",
            "https://github.com/owner/repo",
            "project",
            "",
            false,
            &["opencode"],
        );
        project_agent.path = "/repo/.opencode/skills/foo".to_string();
        let project_agent = skill_row_vm(&project_agent, unity_hub_model::SkillScopeVm::Project);
        assert!(!project_agent.cross_agent);
        assert!(project_agent
            .migration_hint
            .as_deref()
            .is_some_and(|hint| hint.contains(".agents/skills")));
    }

    #[test]
    fn skill_row_vm_marks_user_agents_path_cross_agent() {
        let mut skill = gh_skill(
            "ask-matt",
            "https://github.com/owner/repo",
            "user",
            "",
            false,
            &["universal"],
        );
        skill.path = "/home/a/.agents/skills/ask-matt".to_string();
        let row = skill_row_vm(&skill, unity_hub_model::SkillScopeVm::User);
        assert!(row.cross_agent);
        assert!(row.migration_hint.is_none());
    }
}
