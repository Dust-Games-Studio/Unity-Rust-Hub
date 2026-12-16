use iced::widget::Widget as _;
use iced::widget::{column, pick_list, row};
use iced::{Center, Element, Fill};

use unity_hub_model::{
    LoadState, SkillExportVm, SkillProjectOptionVm, SkillRowVm, SkillScopeVm, SkillsVm, Tone,
    UiAction,
};

use crate::components::{
    action_tooltip, badge, button, card, card_with, checkbox, command_block, divided, empty,
    error_text, hint, icon_button, list_row, loading, mono, notice, page_header, segmented_maybe,
    text_input, ButtonKind, PICK_LIST_PADDING,
};
use crate::fonts;
use crate::icons;
use crate::theme;
use crate::tokens::{font, spacing};
use crate::ui::{self, text};

fn project_selected(vm: &SkillsVm) -> Option<&SkillProjectOptionVm> {
    let path = vm.project.selected_path.as_ref()?;
    vm.project
        .options
        .iter()
        .find(|option| &option.path == path)
}

pub fn view(vm: &SkillsVm) -> Element<'_, UiAction> {
    let reload = action_tooltip(
        icon_button(icons::REFRESH, "Reload", ButtonKind::Secondary),
        "Reload installed skills",
        Some(UiAction::Refresh),
    );

    column![
        page_header(
            "Skills",
            "Installed agent skills and the gh skill commands that manage them.",
            Some(reload),
        ),
        hint("Read first. `gh skill list` scans user and project scopes; installing or updating writes only when you click."),
        user_skills_card(vm),
        project_skills_card(vm),
        install_card(vm),
        update_card(vm),
        export_card(vm),
    ]
    .spacing(spacing::SECTION)
    .boxed()
}

fn user_skills_card(vm: &SkillsVm) -> Element<'_, UiAction> {
    let trailing = match vm.user_skills.data() {
        Some(rows) => badge(format!("{} installed", rows.len()), Tone::Neutral),
        None => badge("gh skill list --scope user", Tone::Neutral),
    };

    card_with(
        "User skills",
        trailing,
        section_body(
            &vm.user_skills,
            "Reading user skills…",
            "No user-installed skills",
            "Install a skill from a GitHub repository below, or let another agent install one into a supported host.",
            |rows| installed_rows(rows, vm.job_running),
        ),
    )
}

fn project_skills_card(vm: &SkillsVm) -> Element<'_, UiAction> {
    let project = &vm.project;
    let selected = project_selected(vm);

    let picker: Element<'_, UiAction> = if project.options.is_empty() {
        text("No registered projects or selected folder")
            .size(font::BODY)
            .style(theme::faint_text)
            .boxed()
    } else {
        pick_list(
            selected,
            project.options.as_slice(),
            |option: &SkillProjectOptionVm| option.label.clone(),
        )
        .on_select(|option| UiAction::SkillProjectSelected(option.path))
        .text_size(ui::font_size(font::BODY))
        .font(fonts::regular())
        .padding(PICK_LIST_PADDING)
        .handle(icons::pick_list_handle(font::ICON_SMALL))
        .style(theme::pick_list)
        .menu_style(theme::menu)
        .width(Fill)
        .placeholder("Choose a project or folder")
        .boxed()
    };

    let mut controls = column![
        text("Project").size(font::BODY).style(theme::primary_text),
        row![
            picker,
            button("Choose folder…", ButtonKind::Secondary)
                .on_press(UiAction::ChooseSkillProjectFolder),
        ]
        .spacing(8)
        .align_y(Center),
    ]
    .spacing(6)
    .width(Fill);
    if let Some(label) = &project.selected_label {
        controls = controls.push(hint(format!("Selected: {label}")));
    }
    if let Some(root) = &project.git_root {
        controls = controls.push(hint(format!("Git root: {root}")));
    }
    if let Some(note) = &project.note {
        controls = controls.push(hint(note.as_str()));
    }

    let trailing = match vm.project_skills.data() {
        Some(rows) => badge(format!("{} installed", rows.len()), Tone::Neutral),
        None => badge("gh skill list --scope project", Tone::Neutral),
    };

    let body = column![
        controls.boxed(),
        section_body(
            &vm.project_skills,
            "Reading project skills…",
            "No project-scope skills",
            "Project-scope skills appear from the selected project's Git root. Install one below with Project scope or let another agent install one into this repository.",
            |rows| installed_rows(rows, vm.job_running),
        ),
    ]
    .spacing(spacing::SMALL + 2.0)
    .width(Fill)
    .boxed();

    card_with("Project skills", trailing, body)
}

fn installed_rows(rows: &[SkillRowVm], job_running: bool) -> Element<'_, UiAction> {
    let missing = rows.iter().filter(|row| !row.github_backed).count();
    let mut body = column![].spacing(spacing::SMALL + 2.0).width(Fill);
    if missing > 0 {
        body = body.push(notice(
            Tone::Warning,
            icons::TRIANGLE_ALERT,
            text(format!(
                "{missing} skill(s) are not installed from a GitHub repository. `gh skill update` cannot update them and the export leaves them out."
            ))
            .size(font::BODY)
            .width(Fill),
        ));
    }
    body = body.push(
        divided(
            rows.iter()
                .map(|row| skill_row(row, job_running))
                .collect::<Vec<_>>(),
        )
        .boxed(),
    );
    body.boxed()
}

fn skill_row(r: &SkillRowVm, job_running: bool) -> Element<'_, UiAction> {
    let mut title = row![text(r.name.as_str())
        .size(font::BODY_LARGE)
        .font(fonts::semibold())]
    .spacing(8)
    .align_y(Center);
    if r.cross_agent {
        title = title.push(badge("cross-agent", Tone::Info));
    } else {
        title = title.push(badge("agent-specific", Tone::Warning));
    }
    if r.pinned {
        title = title.push(badge("pinned", Tone::Info));
    }
    if !r.version.trim().is_empty() {
        title = title.push(mono(r.version.as_str()));
    }
    if !r.github_backed {
        title = title.push(badge("not from GitHub", Tone::Warning));
    }

    let mut details = column![title.boxed(), mono(path_or_dash(r.path.as_str()))]
        .spacing(3)
        .width(Fill);

    if let Some(repository) = &r.repository {
        details = details.push(hint(format!("Source: github.com/{repository}")));
    } else if !r.source_url.trim().is_empty() {
        details = details.push(hint(format!("Source: {}", r.source_url)));
    }
    if !r.agent_hosts.is_empty() {
        details = details.push(hint(format!("Agents: {}", r.agent_hosts.join(", "))));
    }
    if let Some(recommendation) = &r.migration_hint {
        details = details.push(
            text(recommendation.as_str())
                .size(font::SMALL)
                .style(theme::warning_text)
                .boxed(),
        );
    }
    if let Some(warning) = &r.warning {
        details = details.push(
            text(warning.as_str())
                .size(font::SMALL)
                .style(theme::warning_text)
                .boxed(),
        );
    }

    let mut actions = row![].spacing(8).align_y(Center);
    if !r.cross_agent {
        actions = actions.push(
            button("Migrate to .agents", ButtonKind::Secondary).on_press_maybe(
                (!job_running).then_some(UiAction::OpenSkillMigration {
                    scope: r.scope_kind,
                    path: r.path.clone(),
                    migrate_to_agents: true,
                }),
            ),
        );
    }
    actions = actions.push(
        button("Install to agent…", ButtonKind::Secondary).on_press_maybe(
            (!job_running).then_some(UiAction::OpenSkillMigration {
                scope: r.scope_kind,
                path: r.path.clone(),
                migrate_to_agents: false,
            }),
        ),
    );
    details = details.push(actions.boxed());

    list_row(details.boxed())
}

fn install_card(vm: &SkillsVm) -> Element<'_, UiAction> {
    let install = &vm.install;

    let repository = text_field(
        "GitHub repository",
        "owner/repo",
        &install.repository,
        UiAction::SkillRepositoryChanged,
        install.repository_error.as_deref(),
    );
    let skill = text_field(
        "Skill (name or path)",
        "Leave empty when installing every skill",
        &install.skill,
        UiAction::SkillNameChanged,
        install.skill_error.as_deref(),
    );
    let version = text_field(
        "Version or git ref (optional)",
        "v1.2.0 or commit SHA",
        &install.version,
        UiAction::SkillVersionChanged,
        install.version_error.as_deref(),
    );
    let agent_picker = pick_list(
        Some(&install.agent),
        install.agent_options.as_slice(),
        |agent: &String| agent.clone(),
    )
    .on_select(UiAction::SkillAgentChanged)
    .text_size(ui::font_size(font::BODY))
    .font(fonts::regular())
    .padding(PICK_LIST_PADDING)
    .handle(icons::pick_list_handle(font::ICON_SMALL))
    .style(theme::pick_list)
    .menu_style(theme::menu)
    .width(Fill)
    .placeholder("Select an agent");
    let mut agent = column![
        text("Agent").size(font::BODY).style(theme::primary_text),
        agent_picker,
        hint("`universal` writes to the cross-agent `.agents/skills` folder."),
    ]
    .spacing(6);
    if let Some(error) = install.agent_error.as_deref() {
        agent = agent.push(hint(error));
    }
    let agent = agent.boxed();

    let scope_picker = segmented_maybe(scope_options(
        install.scope,
        install.project_scope_available,
    ));

    let mut scope = column![
        text("Scope").size(font::BODY).style(theme::primary_text),
        scope_picker,
    ]
    .spacing(6);

    if let Some(path) = &install.project_scope_path {
        scope = scope.push(hint(format!("Selected project root: {path}")));
    }
    if let Some(note) = &install.project_scope_note {
        scope = scope.push(hint(note.as_str()));
    }

    let options = row![
        checkbox(
            "Install every skill (--all)",
            install.all,
            UiAction::SkillAllToggled,
        ),
        checkbox(
            "Replace existing copies (--force)",
            install.force,
            UiAction::SkillForceToggled,
        ),
    ]
    .spacing(18)
    .wrap();

    let action: Element<'_, UiAction> = if vm.job_running {
        hint("A job is running; wait for it to finish.")
    } else {
        button("Install from GitHub", ButtonKind::Primary)
            .on_press_maybe(
                install
                    .can_install
                    .then_some(UiAction::InstallSkillFromRepo),
            )
            .boxed()
    };

    card(
        "Install from GitHub",
        column![
            repository,
            skill,
            row![column![version].width(Fill), column![agent].width(Fill)]
                .spacing(16)
                .wrap(),
            scope,
            options,
            hint("Exact command:"),
            command_block(install.command.as_str()),
            action,
        ]
        .spacing(spacing::SMALL + 2.0)
        .boxed(),
    )
}

fn scope_options(
    scope: SkillScopeVm,
    project_available: bool,
) -> Vec<(String, bool, Option<UiAction>)> {
    vec![
        (
            SkillScopeVm::Project.label().to_string(),
            scope == SkillScopeVm::Project,
            project_available.then_some(UiAction::SkillScopeChanged(SkillScopeVm::Project)),
        ),
        (
            SkillScopeVm::User.label().to_string(),
            scope == SkillScopeVm::User,
            Some(UiAction::SkillScopeChanged(SkillScopeVm::User)),
        ),
    ]
}

fn text_field<'a>(
    label: &'a str,
    placeholder: &'a str,
    value: &'a str,
    on_input: fn(String) -> UiAction,
    error: Option<&'a str>,
) -> Element<'a, UiAction> {
    let mut field = column![
        text(label).size(font::BODY).style(theme::primary_text),
        text_input(placeholder, value)
            .on_input(on_input)
            .width(Fill),
    ]
    .spacing(6);
    if let Some(error) = error {
        field = field.push(hint(error));
    }
    field.boxed()
}

fn update_card(vm: &SkillsVm) -> Element<'_, UiAction> {
    let actions: Element<'_, UiAction> = if vm.job_running {
        hint("A job is running; wait for it to finish.")
    } else {
        row![
            button("Preview updates (--dry-run)", ButtonKind::Secondary)
                .on_press(UiAction::PreviewSkillUpdate),
            button("Update all", ButtonKind::Primary).on_press(UiAction::UpdateSkills),
        ]
        .spacing(8)
        .wrap()
        .boxed()
    };

    let mut body = column![
        hint("`gh skill update --all` refreshes every GitHub-backed copy it can update and skips skills without a GitHub source."),
    ]
    .spacing(spacing::SMALL + 2.0)
    .width(Fill);
    if let Some(note) = &vm.update_cwd_note {
        body = body.push(hint(note.as_str()));
    }
    body = body
        .push(hint("Preview (`--dry-run`):"))
        .push(command_block(vm.update_dry_run_command.as_str()))
        .push(hint("Update:"))
        .push(command_block(vm.update_command.as_str()))
        .push(actions);

    card("Update installed skills", body.boxed())
}

fn export_card(vm: &SkillsVm) -> Element<'_, UiAction> {
    let included = vm.user_export.included + vm.project_export.included;
    let trailing = badge(format!("{included} GitHub-backed"), Tone::Neutral);

    let body = column![
        hint("Copy a block into another terminal to install every GitHub-backed skill in that scope with `gh skill install`."),
        export_section(
            "User skills",
            &vm.user_export,
            "No user-installed skills come from a GitHub repository, so there is nothing to export.",
        ),
        export_section(
            "Project skills",
            &vm.project_export,
            if vm.project.git_root.is_some() {
                "No project-scope skills come from a GitHub repository, so there is nothing to export."
            } else {
                "Select a project inside a Git repository to export its project-scope skills."
            },
        ),
    ]
    .spacing(spacing::SMALL + 2.0)
    .width(Fill)
    .boxed();

    card_with("Export install commands", trailing, body)
}

fn export_section<'a>(
    label: &'a str,
    export: &'a SkillExportVm,
    empty_hint: &'a str,
) -> Element<'a, UiAction> {
    let mut body = column![text(label).size(font::BODY).style(theme::primary_text),]
        .spacing(spacing::SMALL)
        .width(Fill);

    if !export.skipped.is_empty() {
        body = body.push(notice(
            Tone::Warning,
            icons::TRIANGLE_ALERT,
            text(format!(
                "Skipped (cannot export): {}",
                export.skipped.join(", ")
            ))
            .size(font::BODY)
            .width(Fill),
        ));
    }
    for warning in &export.warnings {
        body = body.push(
            text(warning.as_str())
                .size(font::SMALL)
                .style(theme::warning_text)
                .boxed(),
        );
    }
    if export.command.trim().is_empty() {
        body = body.push(hint(empty_hint));
    } else {
        body = body.push(command_block(export.command.as_str()));
    }
    body.boxed()
}

fn section_body<'a, T>(
    state: &'a LoadState<T>,
    loading_label: &'a str,
    empty_title: &'a str,
    empty_description: &'a str,
    render: impl Fn(&'a T) -> Element<'a, UiAction>,
) -> Element<'a, UiAction> {
    match state {
        LoadState::Idle => empty(empty_title, empty_description),
        LoadState::Loading { previous } => match previous {
            Some(data) => column![loading(loading_label), render(data)]
                .spacing(spacing::SMALL + 2.0)
                .boxed(),
            None => loading(loading_label),
        },
        LoadState::Ready(data) => render(data),
        LoadState::Failed { error, previous } => {
            let mut body = column![error_text(error)].spacing(spacing::SMALL + 2.0);
            if let Some(data) = previous {
                body = body.push(render(data));
            }
            body.boxed()
        }
    }
}

fn path_or_dash(path: &str) -> &str {
    if path.trim().is_empty() {
        "—"
    } else {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_scope_option_is_disabled_without_a_git_root() {
        let unavailable = scope_options(SkillScopeVm::User, false);
        assert_eq!(unavailable.len(), 2);
        assert!(
            unavailable[0].2.is_none(),
            "Project must not emit a click action without a Git root"
        );
        assert!(unavailable[1].1, "User is selected");
        assert!(unavailable[1].2.is_some());

        let available = scope_options(SkillScopeVm::Project, true);
        assert!(available[0].1);
        assert!(available[0].2.is_some());
    }

    #[test]
    fn project_selection_matches_option_by_stable_path() {
        let mut vm = skills_vm_for_test();
        let selected = project_selected(&vm).expect("selected option");
        assert_eq!(selected.path, "/home/ada/Games/Orbital");
        assert_eq!(selected.label, "Orbital — /home/ada/Games/Orbital");

        vm.project.selected_path = Some("/elsewhere/NotListed".to_string());
        assert!(project_selected(&vm).is_none());
    }

    fn skills_vm_for_test() -> SkillsVm {
        use crate::fixtures;
        let vm = fixtures::all()
            .into_iter()
            .find(|fixture| fixture.name == "Skills")
            .expect("skills fixture")
            .view_model;
        let unity_hub_model::PageVm::Skills(skills) = vm.page else {
            panic!("expected the Skills page");
        };
        skills
    }
}
