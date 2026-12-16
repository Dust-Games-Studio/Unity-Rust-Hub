use iced::widget::Widget as _;
use iced::widget::{column, container, pick_list, row, space};
use iced::{Center, Element, Fill, Length};

use unity_hub_model::{
    CheckStatus, ConfirmSkillRemovalVm, EditorModulesVm, InstallCliVm, JobPhase, JobVm, LoadState,
    ModalVm, ModuleOptionVm, NewProjectPreflightState, NewProjectStep, NewProjectVm, Page,
    PruneCandidateVm, PruneEditorsVm, PruneReportVm, RemoveProjectVm, RollbackCliVm,
    SkillMigrationVm, SkillScopeVm, TemplateAuthoringVm, TemplateField, TemplateRowVm, Tone,
    ToolCommandKindVm, ToolId, ToolNotesVm, ToolReleaseNotesVm, ToolUpdateModalVm, UiAction,
    UpgradeCloudChoice, UpgradeProjectVm, VerifyCheckVm, VerifyEditorVm, VerifyResultVm,
};

use crate::components::command_block;
use crate::components::{
    action_tooltip, badge, button, caption, checkbox, detail_column, divided, divider, error_text,
    field_label, hint, icon_button, icon_only, loading, mono, mono_wrapping, notice, scroll,
    text_input, ButtonKind, COMPACT, PICK_LIST_PADDING,
};
use crate::fonts;
use crate::icons::{self, icon};
use crate::theme;
use crate::tokens::font;
use crate::ui::{self, text};

const DIALOG_WIDTH: f32 = 560.0;
const WIDE_DIALOG_WIDTH: f32 = 760.0;

pub fn view(modal: &ModalVm) -> Element<'_, UiAction> {
    let card = match modal {
        ModalVm::InstallCli(vm) => install_cli_modal(vm),
        ModalVm::ToolUpdate(vm) => tool_update_modal(vm),
        ModalVm::EditorModules(vm) => editor_modules_modal(vm),
        ModalVm::UpgradeProject(vm) => upgrade_modal(vm),
        ModalVm::RemoveProject(vm) => remove_project_modal(vm),
        ModalVm::NewProject(vm) => new_project_modal(vm),
        ModalVm::TemplateAuthoring(vm) => template_authoring_modal(vm),
        ModalVm::PruneEditors(vm) => prune_modal(vm),
        ModalVm::VerifyEditor(vm) => verify_modal(vm),
        ModalVm::RollbackCli(vm) => rollback_cli_modal(vm),
        ModalVm::SkillMigration(vm) => skill_migration_modal(vm),
        ModalVm::ConfirmSkillRemoval(vm) => confirm_skill_removal_modal(vm),
    };

    container(iced::widget::center(card).padding(24))
        .width(Fill)
        .height(Fill)
        .style(theme::modal_screen)
        .boxed()
}

/// The round close action shared by both dialog frames.
fn close_dialog_button() -> Element<'static, UiAction> {
    action_tooltip(
        icon_only(icons::X, ButtonKind::Round),
        "Close dialog",
        Some(UiAction::CloseModal),
    )
}

/// Shared dialog frame: title and subtitle with a round close button, the
/// body, and the actions right-aligned under a hairline.
fn dialog<'a>(
    title: impl Into<String>,
    subtitle: impl Into<String>,
    body: Element<'a, UiAction>,
    actions: Element<'a, UiAction>,
) -> Element<'a, UiAction> {
    dialog_sized(DIALOG_WIDTH, title, subtitle, body, actions)
}

fn dialog_sized<'a>(
    width: f32,
    title: impl Into<String>,
    subtitle: impl Into<String>,
    body: Element<'a, UiAction>,
    actions: Element<'a, UiAction>,
) -> Element<'a, UiAction> {
    let header = row![
        column![
            text(title.into())
                .size(font::MODAL_TITLE)
                .font(fonts::semibold())
                .style(theme::primary_text),
            text(subtitle.into())
                .size(font::BODY_LARGE)
                .style(theme::muted_text),
        ]
        .spacing(4)
        .width(Fill),
        close_dialog_button(),
    ]
    .spacing(16)
    .align_y(iced::Alignment::Start);

    container(
        column![
            header,
            body,
            divider(),
            row![space().width(Fill), actions].align_y(Center),
        ]
        .spacing(22),
    )
    .width(width)
    .padding(28)
    .style(theme::modal)
    .boxed()
}

fn labelled<'a>(label: &'a str, control: Element<'a, UiAction>) -> Element<'a, UiAction> {
    column![field_label(label), control].spacing(8).boxed()
}

fn styled_pick_list<'a>(
    options: Vec<String>,
    selected: Option<String>,
    on_select: impl Fn(String) -> UiAction + 'a,
    placeholder: &str,
) -> Element<'a, UiAction> {
    pick_list(selected, options, |option: &String| option.clone())
        .on_select(on_select)
        .text_size(ui::font_size(font::BODY))
        .font(fonts::regular())
        .padding(PICK_LIST_PADDING)
        .handle(icons::pick_list_handle(font::ICON_SMALL))
        .style(theme::pick_list)
        .menu_style(theme::menu)
        .width(Fill)
        .placeholder(placeholder.to_string())
        .boxed()
}

fn install_cli_modal(vm: &InstallCliVm) -> Element<'_, UiAction> {
    let body = column![
        labelled(
            "Release channel",
            styled_pick_list(
                vm.channels.clone(),
                Some(vm.selected_channel.clone()),
                UiAction::CliChannelChanged,
                "Select a channel",
            ),
        ),
        container(
            column![
                caption("Official installer command"),
                command_block(vm.command_preview.as_str()),
                hint("UNITY_CLI_SKIP_SETUP=1 is set so the installer does not block on its interactive setup."),
            ]
            .spacing(8),
        )
        .padding([14.0, 16.0])
        .width(Fill)
        .style(theme::raised),
        checkbox(
            "I understand this downloads and executes Unity's installer script from unity.com",
            vm.consent,
            UiAction::CliConsentToggled,
        ),
    ]
    .spacing(20);

    let actions = row![
        button("Cancel", ButtonKind::Ghost).on_press(UiAction::CloseModal),
        icon_button(icons::DOWNLOAD, "Run installer", ButtonKind::Primary)
            .on_press_maybe(vm.can_install.then_some(UiAction::InstallCli)),
    ]
    .spacing(8);

    dialog(
        "Install the Unity CLI",
        "Unity's official installer runs locally. This app does not bundle the CLI.",
        body.boxed(),
        actions.boxed(),
    )
}

/// The shared review dialog for a toolchain update.
///
/// The notes are the point of the dialog: the update only runs after the
/// releases between the installed and target versions were read. A plan that
/// cannot run inside the Hub (a package manager, for example) is still shown
/// verbatim, but its only action is Copy.
fn tool_update_modal(vm: &ToolUpdateModalVm) -> Element<'_, UiAction> {
    let mut body = column![].spacing(18).width(Fill);

    if vm.job_running {
        body = body.push(notice(
            Tone::Info,
            icons::LOADER,
            column![
                text("Updating… the CLI is still running.")
                    .size(font::BODY)
                    .font(fonts::medium()),
                hint("The raw log and Cancel are on the job card. Closing this dialog does not stop the job."),
            ]
            .spacing(6)
            .boxed(),
        ));
    }

    body = body.push(tool_update_notes(&vm.notes, vm.tool));

    if vm.method.is_some() || vm.command.is_some() {
        body = body.push(tool_update_command(vm));
    }

    dialog_sized(
        WIDE_DIALOG_WIDTH,
        vm.name.clone(),
        tool_update_subtitle(vm),
        body.boxed(),
        tool_update_actions(vm),
    )
}

/// The version pair plus the notes' own release date and source, when the
/// controller has them.
fn tool_update_subtitle(vm: &ToolUpdateModalVm) -> String {
    let mut subtitle = format!("{} → {}", vm.current, vm.target);

    if let Some(release) = vm.notes.data().and_then(|notes| notes.releases.first()) {
        if let Some(date) = release.published_at.as_deref() {
            subtitle.push_str(&format!(" · {} published {date}", release.version));
        }
    }

    if let Some(url) = vm.release_url.as_deref() {
        subtitle.push_str(" · ");
        subtitle.push_str(short_release_source(url));
    }

    subtitle
}

fn short_release_source(url: &str) -> &str {
    url.strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url)
}

fn tool_update_notes(notes: &LoadState<ToolNotesVm>, tool: ToolId) -> Element<'_, UiAction> {
    match notes {
        LoadState::Idle => loading("Reading release notes…"),
        LoadState::Loading { previous } => {
            let mut body = column![loading("Reading release notes…")]
                .spacing(12)
                .width(Fill);
            if let Some(notes) = previous {
                body = body.push(tool_update_notes_ready(notes));
            }
            body.boxed()
        }
        LoadState::Failed { error, previous } => {
            let mut body = column![error_text(error)].spacing(12).width(Fill);
            body = body.push(action_tooltip(
                icon_button(icons::REFRESH, "Retry", ButtonKind::Secondary).padding(COMPACT),
                "Retry release notes",
                Some(UiAction::ReviewToolUpdate(tool)),
            ));
            if let Some(notes) = previous {
                body = body.push(tool_update_notes_ready(notes));
            }
            body.boxed()
        }
        LoadState::Ready(notes) => tool_update_notes_ready(notes),
    }
}

fn tool_update_notes_ready(notes: &ToolNotesVm) -> Element<'_, UiAction> {
    let mut body = column![].spacing(14).width(Fill);

    if notes.breaking_count > 0 {
        let mut items = column![].spacing(8).width(Fill);
        for release in &notes.releases {
            for item in &release.breaking {
                items = items.push(
                    column![
                        text(item.text.as_str())
                            .size(font::BODY)
                            .font(fonts::medium()),
                        hint(format!("{} · {}", item.section, item.reason)),
                    ]
                    .spacing(2)
                    .width(Fill)
                    .boxed(),
                );
            }
        }

        body = body.push(notice(
            Tone::Danger,
            icons::TRIANGLE_ALERT,
            column![
                text(format!(
                    "{} breaking change{}",
                    notes.breaking_count,
                    if notes.breaking_count == 1 { "" } else { "s" }
                ))
                .size(font::BODY_LARGE)
                .font(fonts::medium()),
                items,
            ]
            .spacing(8)
            .boxed(),
        ));
    } else {
        body = body.push(hint("The release notes do not mark a breaking change."));
    }

    if notes.latest_only {
        body = body.push(hint(
            "The target release was not in the fetched notes, so only the newest release is shown.",
        ));
    }

    if notes.releases.is_empty() {
        body = body.push(hint("The release notes contained no readable entries."));
    } else {
        let blocks = column(
            notes
                .releases
                .iter()
                .map(tool_release_block)
                .collect::<Vec<_>>(),
        )
        .spacing(10)
        .width(Fill);
        body = body.push(
            container(scroll(blocks.boxed()))
                .height(Length::Fit.max(300.0))
                .width(Fill)
                .boxed(),
        );
    }

    body.boxed()
}

/// One release's grouped notes. A body the parser could not read falls back to
/// its raw text so nothing is silently hidden.
fn tool_release_block(release: &ToolReleaseNotesVm) -> Element<'_, UiAction> {
    let mut header = row![text(release.version.as_str())
        .size(font::BODY_LARGE)
        .font(fonts::mono())]
    .spacing(10)
    .align_y(Center);

    if let Some(date) = &release.published_at {
        header = header.push(
            text(date.as_str())
                .size(font::SMALL)
                .style(theme::muted_text)
                .boxed(),
        );
    }
    if release.parse_empty {
        header = header.push(badge("raw", Tone::Neutral));
    }
    if !release.breaking.is_empty() {
        header = header.push(badge("breaking", Tone::Danger));
    }

    let mut content = column![header].spacing(10).width(Fill);

    if release.parse_empty {
        content = content.push(
            container(scroll(mono_wrapping(release.raw.as_str())))
                .height(Length::Fit.max(180.0))
                .width(Fill)
                .padding(12)
                .style(theme::inset)
                .boxed(),
        );
    } else if release.sections.is_empty() {
        content = content.push(hint("This release has no sectioned notes."));
    } else {
        for section in &release.sections {
            let mut entries = column![].spacing(4).width(Fill);
            for entry in &section.entries {
                entries = entries.push(
                    text(format!("• {entry}"))
                        .size(font::BODY)
                        .line_height(1.5)
                        .style(theme::muted_text)
                        .width(Fill)
                        .boxed(),
                );
            }
            content = content.push(
                column![caption(section.title.clone()), entries]
                    .spacing(6)
                    .width(Fill)
                    .boxed(),
            );
        }
    }

    container(content)
        .padding(16)
        .width(Fill)
        .style(theme::outline)
        .boxed()
}

/// The plan the controller resolved: how it runs and the exact command. A
/// copy-only plan is never shown with an enabled Update button.
fn tool_update_command(vm: &ToolUpdateModalVm) -> Element<'_, UiAction> {
    let mut section = column![].spacing(8).width(Fill);

    if let Some(method) = &vm.method {
        section = section.push(
            row![
                caption("Update method"),
                text(method.as_str())
                    .size(font::SMALL)
                    .style(theme::muted_text),
            ]
            .spacing(10)
            .align_y(Center)
            .boxed(),
        );
    }

    if let Some(command) = &vm.command {
        let copy_only = vm.command_kind == ToolCommandKindVm::Copy;
        let mut preview = column![caption(if copy_only {
            "Command · run it outside the Hub"
        } else {
            "Exact command"
        })]
        .spacing(8)
        .width(Fill);

        let mut command_row = row![text(command.as_str())
            .size(font::MONO)
            .font(fonts::mono())
            .line_height(1.5)
            .width(Fill)]
        .spacing(12)
        .align_y(Center);

        command_row = command_row.push(action_tooltip(
            icon_button(icons::COPY, "Copy command", ButtonKind::Secondary).padding(COMPACT),
            "Copy command",
            Some(UiAction::CopyToolUpdateCommand(vm.tool)),
        ));

        preview = preview.push(
            container(command_row)
                .padding([12.0, 14.0])
                .width(Fill)
                .style(theme::inset)
                .boxed(),
        );
        section = section.push(preview.boxed());
    }

    if let Some(note) = &vm.command_note {
        section = section.push(hint(note.as_str()));
    }

    section.boxed()
}

/// Cancel, the release page when there is one, and the primary Update only
/// when the controller says the notes were read and the plan may run. Every
/// blocked state leaves the disabled primary in place and names its reason.
fn tool_update_actions(vm: &ToolUpdateModalVm) -> Element<'_, UiAction> {
    let mut actions =
        row![button("Cancel", ButtonKind::Ghost).on_press(UiAction::CloseToolUpdate)].spacing(8);

    if let Some(url) = &vm.release_url {
        actions = actions.push(
            icon_button(
                icons::EXTERNAL_LINK,
                "Open release page",
                ButtonKind::Secondary,
            )
            .on_press(UiAction::OpenExternalUrl(url.clone()))
            .boxed(),
        );
    }

    actions = actions.push(
        icon_button(icons::CIRCLE_ARROW_UP, "Update", ButtonKind::Primary)
            .on_press_maybe(vm.can_apply.then_some(UiAction::ApplyToolUpdate(vm.tool)))
            .boxed(),
    );

    let mut footer = column![].spacing(8).align_x(iced::Alignment::End);
    if let Some(reason) = &vm.blocked_reason {
        footer = footer.push(hint(reason.as_str()));
    }
    footer = footer.push(actions.boxed());
    footer.boxed()
}

fn editor_modules_modal(vm: &EditorModulesVm) -> Element<'_, UiAction> {
    let installed: Element<'_, UiAction> = if vm.installed_modules.is_empty() {
        hint("No modules reported.")
    } else {
        text(vm.installed_modules.join(" · "))
            .size(font::BODY)
            .style(theme::muted_text)
            .into()
    };

    let module_list: Element<'_, UiAction> = if let Some(error) = vm.modules.error() {
        error_text(error)
    } else if let Some(modules) = vm.modules.data() {
        let list = divided(
            modules
                .iter()
                .map(|module| {
                    container(module_checkbox(module))
                        .padding([13.0, 16.0])
                        .width(Fill)
                        .boxed()
                })
                .collect(),
        );
        container(container(scroll(list.boxed())).height(Length::Fit.max(280.0)))
            .width(Fill)
            .style(theme::outline)
            .boxed()
    } else if vm.modules.is_loading() {
        loading("Loading modules…")
    } else {
        hint("Load modules for this Editor to add them.")
    };

    let mut body_column = column![
        labelled("Installed", installed),
        labelled("Available", module_list),
        checkbox(
            "I accept the module license agreements (--accept-eula)",
            vm.accept_eula,
            UiAction::DialogEulaToggled,
        ),
        row![
            container(
                column![
                    field_label("Download retries (0 disables)"),
                    text_input("2", &vm.retries_input)
                        .on_input(UiAction::DialogRetriesChanged),
                ]
                .spacing(6)
            )
            .width(Fill),
            container(
                column![
                    field_label("Portable download directory (optional)"),
                    text_input("./.unity", &vm.download_directory)
                        .on_input(UiAction::DialogDownloadDirectoryChanged),
                ]
                .spacing(6)
            )
            .width(Fill),
        ]
        .spacing(16),
        hint("Retries passed as --retries; 0 disables. A directory targets a portable install and is passed as --download-directory."),
    ]
    .spacing(20);

    if let Some(error) = &vm.retries_error {
        body_column = body_column.push(hint(error.as_str()));
    }

    body_column = body_column.push(hint("Exact command"));
    body_column = body_column.push(command_block(vm.command_preview.as_str()));

    let body = body_column;

    let actions = row![
        button("Cancel", ButtonKind::Ghost).on_press(UiAction::CloseModal),
        icon_button(
            icons::DOWNLOAD,
            format!("Install {} module(s)", vm.selected_count),
            ButtonKind::Primary,
        )
        .on_press_maybe(vm.can_install.then_some(UiAction::StartInstallModules)),
    ]
    .spacing(8);

    let subtitle = if vm.architecture.trim().is_empty() {
        "Only modules that are not already installed are listed.".to_string()
    } else {
        format!(
            "{} build · Only modules that are not already installed are listed.",
            vm.architecture
        )
    };

    dialog(
        format!("Modules for Unity {}", vm.editor_version),
        subtitle,
        body.boxed(),
        actions.boxed(),
    )
}

fn module_checkbox(module: &ModuleOptionVm) -> Element<'static, UiAction> {
    let id = module.id.clone();
    checkbox(module.label.clone(), module.selected, move |value| {
        UiAction::ToggleDialogModule(id.clone(), value)
    })
    .width(Fill)
    .boxed()
}

fn version_cell<'a>(
    label: &'a str,
    version: String,
    architecture: Option<String>,
    end: bool,
) -> Element<'a, UiAction> {
    let mut content = column![
        caption(label),
        text(version)
            .size(font::BODY_LARGE + 1.0)
            .font(fonts::mono()),
    ]
    .spacing(4);
    if let Some(architecture) = architecture.filter(|value| !value.trim().is_empty()) {
        content = content.push(
            text(architecture)
                .size(font::SMALL)
                .font(fonts::mono())
                .style(theme::muted_text)
                .boxed(),
        );
    }

    if end {
        container(content.align_x(iced::Alignment::End))
            .width(Fill)
            .align_right(Fill)
            .boxed()
    } else {
        container(content).width(Fill).boxed()
    }
}

fn upgrade_modal(vm: &UpgradeProjectVm) -> Element<'_, UiAction> {
    let picker: Element<'_, UiAction> = if vm.target_options.is_empty() {
        notice(
            Tone::Warning,
            icons::TRIANGLE_ALERT,
            text("No other Editor version is installed. Install one on the Editors page first.")
                .size(font::BODY)
                .style(theme::muted_text),
        )
    } else {
        styled_pick_list(
            vm.target_options.clone(),
            vm.selected_target.clone(),
            UiAction::UpgradeTargetChanged,
            "Select an installed Editor",
        )
    };

    let target_note: Element<'_, UiAction> = match &vm.target_note {
        Some(note) => notice(
            Tone::Info,
            icons::INFO,
            text(note.as_str())
                .size(font::BODY)
                .line_height(1.55)
                .style(theme::muted_text),
        ),
        None => space().height(0).boxed(),
    };

    let strip = container(
        row![
            version_cell(
                "Current",
                vm.current_version.clone(),
                Some(vm.current_architecture.clone()),
                false,
            ),
            icon(icons::ARROW_RIGHT, font::ICON).style(theme::faint_text),
            version_cell(
                "Target",
                vm.selected_target
                    .clone()
                    .unwrap_or_else(|| "—".to_string()),
                None,
                true,
            ),
        ]
        .spacing(16)
        .align_y(Center),
    )
    .padding([18.0, 20.0])
    .width(Fill)
    .style(theme::raised);

    // Unity 6.7+ refuses an unlinked project until one of the three Cloud
    // choices is made. The dialog already knows the target, so it can show
    // the choice before the CLI has to reject the job.
    let cloud: Element<'_, UiAction> = if vm.cloud_choice_required {
        let choices = UpgradeCloudChoice::ALL
            .into_iter()
            .map(|choice| {
                (
                    choice.label().to_string(),
                    vm.cloud_choice == choice,
                    UiAction::UpgradeCloudChoiceChanged(choice),
                )
            })
            .collect();
        let mut section = column![
            labelled("Unity Cloud", crate::components::segmented(choices)),
            hint("Linking a project to Unity Cloud turns on build-profile diagnostics by default. Choose No Cloud to upgrade without linking."),
        ]
        .spacing(8);
        if vm.cloud_choice == UpgradeCloudChoice::ExistingCloud {
            section = section.push(
                text_input("Cloud project id or name", vm.cloud_project.as_str())
                    .on_input(UiAction::UpgradeCloudProjectChanged)
                    .boxed(),
            );
        }
        section.boxed()
    } else {
        space().height(0).boxed()
    };

    let mut body = column![
        strip,
        column![
            labelled("Target Editor version", picker),
            target_note,
            cloud,
            mono(vm.project_path_short.as_str()),
        ]
        .spacing(12),
        notice(
            Tone::Warning,
            icons::TRIANGLE_ALERT,
            text("Runs `unity projects upgrade <path> --to <version> --yes`. It can update ProjectVersion.txt, open the Editor, and run API upgrades. Close the project in any running Editor and commit or back up first.")
                .size(font::BODY)
                .line_height(1.55)
                .style(theme::muted_text),
        ),
    ];

    if vm.upgrade_job_running {
        body = body.push(notice(
            Tone::Info,
            icons::INFO,
            text("Upgrading… Closing this dialog does not stop the job; the job card has the log and Cancel.")
                .size(font::BODY)
                .line_height(1.55)
                .style(theme::muted_text),
        ));
    }

    if let Some(error) = &vm.error {
        body = body.push(error_text(error));
    }

    body = body.push(
        checkbox(
            "I understand and want to upgrade this project now",
            vm.confirmed,
            UiAction::UpgradeConfirmed,
        )
        .boxed(),
    );
    let body = body.spacing(20);

    let close_label = if vm.upgrade_job_running {
        "Close"
    } else {
        "Cancel"
    };
    let actions = row![
        button(close_label, ButtonKind::Ghost).on_press(UiAction::CloseModal),
        button("Upgrade project", ButtonKind::Primary)
            .on_press_maybe(vm.can_upgrade.then_some(UiAction::StartUpgrade)),
    ]
    .spacing(8);

    dialog(
        "Change Editor version",
        vm.project_title.as_str(),
        body.boxed(),
        actions.boxed(),
    )
}

fn remove_project_modal(vm: &RemoveProjectVm) -> Element<'_, UiAction> {
    let body = column![
        mono(vm.project_path_short.as_str()),
        notice(
            Tone::Warning,
            icons::TRIANGLE_ALERT,
            text("This removes the project from the Unity Hub registry. Files on disk are not deleted.")
                .size(font::BODY)
                .line_height(1.55)
                .style(theme::muted_text),
        ),
    ]
    .spacing(20);

    let actions = row![
        button("Cancel", ButtonKind::Ghost).on_press(UiAction::CloseModal),
        button("Remove project", ButtonKind::Danger).on_press(UiAction::ConfirmProjectRemove),
    ]
    .spacing(8);

    dialog(
        "Remove project",
        vm.project_title.as_str(),
        body.boxed(),
        actions.boxed(),
    )
}

/// Review-and-confirm dialog for `unity editors prune`.
///
/// The candidate list is always drawn before either destructive action. The
/// two actions are deliberately separate: one deletes Editor files, the other
/// only edits the registry.
fn prune_modal(vm: &PruneEditorsVm) -> Element<'_, UiAction> {
    let mut body = column![
        command_block(vm.scan_command.as_str()),
        hint("Report only. Scanning removes nothing; every removal needs the confirmation below."),
    ]
    .spacing(16);

    if vm.job_running {
        body = body.push(notice(
            Tone::Info,
            icons::LOADER,
            column![
                text("Removing… the CLI is still running.")
                    .size(font::BODY)
                    .font(fonts::medium()),
                hint("The raw NDJSON log and Cancel are on the job card. Close this dialog to reach them; closing does not stop the job."),
            ]
            .spacing(6)
            .boxed(),
        ));
    }

    body = body.push(prune_report_body(&vm.report));

    if let Some(error) = &vm.error {
        body = body.push(error_text(error));
    }

    let ready = match &vm.report {
        LoadState::Ready(report) => Some(report),
        _ => None,
    };

    if ready.is_some_and(|report| !report.unused.is_empty()) {
        body = body.push(
            checkbox(
                vm.confirm_label.clone(),
                vm.confirmed,
                UiAction::PruneConfirmed,
            )
            .boxed(),
        );
        if vm.force_available {
            body = body.push(
                checkbox(
                    "The running-Editor check could not complete. Remove anyway (--force).",
                    vm.force,
                    UiAction::PruneForceToggled,
                )
                .boxed(),
            );
        }
        body = body.push(hint(format!(
            "Runs `{}`. The job streams its raw log to the job card.",
            vm.remove_command
        )));
    }

    if let Some(report) = ready.filter(|report| !report.missing.is_empty()) {
        body = body.push(missing_section(vm, report));
    }

    let mut actions = row![
        button("Cancel", ButtonKind::Ghost).on_press(UiAction::CloseModal),
        button("Refresh report", ButtonKind::Secondary).on_press(UiAction::PruneScan),
    ]
    .spacing(8);
    if ready.is_some_and(|report| !report.unused.is_empty()) {
        actions = actions.push(
            icon_button(icons::TRASH, vm.remove_label.clone(), ButtonKind::Danger)
                .on_press_maybe(vm.can_remove.then_some(UiAction::StartPruneRemove))
                .boxed(),
        );
    }

    dialog_sized(
        WIDE_DIALOG_WIDTH,
        "Review unused Editors",
        "The CLI reports which installed builds no registered project uses. Nothing runs until you confirm.",
        body.boxed(),
        actions.boxed(),
    )
}

fn prune_report_body(report: &LoadState<PruneReportVm>) -> Element<'_, UiAction> {
    match report {
        LoadState::Idle => hint("Scan installed Editors to see prune candidates."),
        LoadState::Loading { previous } => match previous {
            Some(report) => column![
                loading("Rescanning installed Editors…"),
                prune_report_ready(report)
            ]
            .spacing(12)
            .boxed(),
            None => loading("Scanning installed Editors…"),
        },
        LoadState::Failed { error, .. } => error_text(error),
        LoadState::Ready(report) => prune_report_ready(report),
    }
}

fn prune_report_ready(report: &PruneReportVm) -> Element<'_, UiAction> {
    let mut body = column![].spacing(12);

    if report.unused.is_empty() {
        body = body.push(hint("No unused Editors were reported."));
    } else {
        body = body.push(caption(format!(
            "Unused · {} candidate{}",
            report.unused.len(),
            if report.unused.len() == 1 { "" } else { "s" }
        )));
        body = body.push(
            container(scroll(
                divided(
                    report
                        .unused
                        .iter()
                        .map(prune_candidate_row)
                        .collect::<Vec<_>>(),
                )
                .boxed(),
            ))
            .height(Length::Fit.max(240.0))
            .width(Fill)
            .style(theme::outline)
            .boxed(),
        );
        body = body.push(
            row![
                detail_column("Reclaimable", report.reclaimable.as_str()),
                detail_column("Removal", "Deletes the Editor folders"),
            ]
            .spacing(20)
            .boxed(),
        );
    }

    if !report.missing.is_empty() {
        body = body.push(hint(format!(
            "{} registry entr{} also point at folders that no longer exist; see the separate action below.",
            report.missing.len(),
            if report.missing.len() == 1 {
                "y"
            } else {
                "ies"
            }
        )));
    }

    body.boxed()
}

fn prune_candidate_row(candidate: &PruneCandidateVm) -> Element<'_, UiAction> {
    let architecture = if candidate.architecture.trim().is_empty() {
        "host build".to_string()
    } else {
        candidate.architecture.clone()
    };

    container(
        column![
            row![
                text(candidate.version.as_str())
                    .size(font::BODY_LARGE)
                    .font(fonts::mono()),
                badge(architecture, Tone::Neutral),
                container(
                    text(candidate.size.as_deref().unwrap_or("size not reported"))
                        .size(font::SMALL)
                        .style(theme::muted_text)
                )
                .width(Fill)
                .align_right(Fill),
            ]
            .spacing(10)
            .align_y(Center),
            hint(candidate.reason.as_str()),
            mono(candidate.path.as_str()),
        ]
        .spacing(4),
    )
    .padding([10.0, 0.0])
    .width(Fill)
    .boxed()
}

/// The registry-only action sits in its own outlined block so it cannot be
/// mistaken for the file-deleting removal above.
fn missing_section<'a>(vm: &'a PruneEditorsVm, report: &'a PruneReportVm) -> Element<'a, UiAction> {
    let list = divided(
        report
            .missing
            .iter()
            .map(prune_candidate_row)
            .collect::<Vec<_>>(),
    );

    container(
        column![
            caption(format!(
                "Missing install paths · {} entr{}",
                report.missing.len(),
                if report.missing.len() == 1 { "y" } else { "ies" }
            )),
            notice(
                Tone::Info,
                icons::INFO,
                text("Removing these entries changes the registry only. No files are deleted: the folders are already gone.")
                    .size(font::BODY)
                    .line_height(1.5)
                    .style(theme::muted_text),
            ),
            list,
            checkbox(
                vm.missing_confirm_label.clone(),
                vm.missing_confirmed,
                UiAction::PruneMissingConfirmed,
            ),
            row![
                button(vm.missing_label.clone(), ButtonKind::Secondary)
                    .on_press_maybe(
                        vm.can_remove_missing
                            .then_some(UiAction::StartPruneRemoveMissing)
                    ),
                hint(format!("Runs `{}`.", vm.missing_command)),
            ]
            .spacing(12)
            .align_y(Center),
        ]
        .spacing(12),
    )
    .padding(16)
    .width(Fill)
    .style(theme::outline)
    .boxed()
}

fn verify_modal(vm: &VerifyEditorVm) -> Element<'_, UiAction> {
    let build = if vm.architecture.trim().is_empty() {
        "host build".to_string()
    } else {
        vm.architecture.clone()
    };
    let subtitle = format!("Structural check of Unity {} · {build}", vm.version);

    let body = column![
        command_block(vm.command.as_str()),
        verify_state(&vm.state, vm.show_raw)
    ]
    .spacing(16);

    let failed = vm.state.data().map(|result| !result.ok).unwrap_or(false);
    let mut actions = row![
        button("Close", ButtonKind::Ghost).on_press(UiAction::CloseModal),
        button("Verify again", ButtonKind::Secondary).on_press(UiAction::OpenVerify(
            vm.version.clone(),
            vm.architecture.clone(),
        )),
    ]
    .spacing(8);
    if failed {
        actions = actions.push(
            button(
                if vm.show_raw {
                    "Hide raw log"
                } else {
                    "Show raw log"
                },
                ButtonKind::Ghost,
            )
            .on_press(UiAction::ToggleVerifyRaw)
            .boxed(),
        );
    }

    dialog_sized(
        WIDE_DIALOG_WIDTH,
        format!("Verify Unity {}", vm.version),
        subtitle,
        body.boxed(),
        actions.boxed(),
    )
}

// ---------------------------------------------------------------------------
// New Project wizard

const WIZARD_WIDTH: f32 = 760.0;

fn steps(active: NewProjectStep) -> Element<'static, UiAction> {
    let mut row = row![].spacing(8).align_y(Center);
    for (index, step) in [
        NewProjectStep::Details,
        NewProjectStep::Editor,
        NewProjectStep::Template,
        NewProjectStep::Review,
    ]
    .into_iter()
    .enumerate()
    {
        if index > 0 {
            row = row.push(
                icon(icons::CHEVRON_RIGHT, font::ICON_SMALL)
                    .style(theme::faint_text)
                    .boxed(),
            );
        }
        let selected = step.index() <= active.index();
        let label: Element<'static, UiAction> = text(format!("{}. {}", index + 1, step.label()))
            .size(font::SMALL)
            .style(if selected {
                theme::primary_text
            } else {
                theme::faint_text
            })
            .boxed();
        row = row.push(label);
    }
    row.boxed()
}

fn new_project_modal(vm: &NewProjectVm) -> Element<'_, UiAction> {
    let body: Element<'_, UiAction> = match vm.step {
        NewProjectStep::Details => details_step(vm),
        NewProjectStep::Editor => editor_step(vm),
        NewProjectStep::Template => template_step(vm),
        NewProjectStep::Review => review_step(vm),
        NewProjectStep::Result => result_step(vm),
    };

    let mut actions = row![].spacing(8);
    if vm.step != NewProjectStep::Details && vm.step != NewProjectStep::Result {
        actions =
            actions.push(button("Back", ButtonKind::Ghost).on_press(UiAction::NewProjectBack));
    }
    if vm.step == NewProjectStep::Result {
        if let Some(result) = &vm.result {
            if result.success {
                if let Some(path) = &result.path {
                    actions = actions.push(
                        icon_button(icons::PLAY, "Open project", ButtonKind::Primary)
                            .on_press(UiAction::OpenProject(path.clone())),
                    );
                }
            }
        }
        actions =
            actions.push(button("Close", ButtonKind::Secondary).on_press(UiAction::CloseModal));
    } else {
        actions = actions.push(button("Cancel", ButtonKind::Ghost).on_press(UiAction::CloseModal));
        if vm.step == NewProjectStep::Review {
            actions = actions.push(
                icon_button(icons::PLUS, "Create project", ButtonKind::Primary).on_press_maybe(
                    (vm.preflight.can_continue && vm.issues.is_empty())
                        .then_some(UiAction::StartNewProject),
                ),
            );
        } else {
            actions = actions
                .push(button("Continue", ButtonKind::Primary).on_press(UiAction::NewProjectNext));
        }
    }

    wizard_dialog_actual(
        "New project",
        vm.step,
        vm.step.label().to_string(),
        body,
        actions.boxed(),
    )
}

fn wizard_dialog_actual<'a>(
    title: &'a str,
    active: NewProjectStep,
    subtitle: String,
    body: Element<'a, UiAction>,
    actions: Element<'a, UiAction>,
) -> Element<'a, UiAction> {
    dialog_frame(title, subtitle, steps(active), body, actions)
}

fn wide_dialog<'a>(
    title: &'a str,
    subtitle: String,
    body: Element<'a, UiAction>,
    actions: Element<'a, UiAction>,
) -> Element<'a, UiAction> {
    dialog_frame(title, subtitle, space().height(0).boxed(), body, actions)
}

fn dialog_frame<'a>(
    title: &'a str,
    subtitle: String,
    progress: Element<'a, UiAction>,
    body: Element<'a, UiAction>,
    actions: Element<'a, UiAction>,
) -> Element<'a, UiAction> {
    let header = row![
        column![
            text(title)
                .size(font::MODAL_TITLE)
                .font(fonts::semibold())
                .style(theme::primary_text),
            text(subtitle).size(font::BODY).style(theme::muted_text),
        ]
        .spacing(4)
        .width(Fill),
        close_dialog_button(),
    ]
    .spacing(16)
    .align_y(iced::Alignment::Start);

    container(
        column![
            header,
            progress,
            container(scroll(body))
                .height(Length::Fit.max(440.0))
                .width(Fill)
                .padding([0.0, 2.0]),
            divider(),
            row![space().width(Fill), actions].align_y(Center),
        ]
        .spacing(18),
    )
    .width(WIZARD_WIDTH)
    .padding(28)
    .style(theme::modal)
    .boxed()
}

fn details_step(vm: &NewProjectVm) -> Element<'_, UiAction> {
    let parent_row = row![
        text_input("Choose a folder", vm.form.parent_dir.as_str())
            .on_input(|value| UiAction::NewProjectFieldChanged(
                unity_hub_model::NewProjectField::ParentDir,
                value
            ))
            .width(Fill),
        action_tooltip(
            icon_button(icons::FOLDER_OPEN, "Browse", ButtonKind::Secondary),
            "Browse for folder",
            Some(UiAction::NewProjectBrowseParent),
        ),
    ]
    .spacing(10)
    .align_y(Center);

    column![
        labelled(
            "Project name",
            text_input("MyGame", vm.form.name.as_str())
                .on_input(|value| UiAction::NewProjectFieldChanged(
                    unity_hub_model::NewProjectField::Name,
                    value
                ))
                .boxed(),
        ),
        labelled("Parent folder", parent_row.boxed()),
        hint("The project is created in a new folder inside the parent folder."),
        issues(vm),
        preflight(vm),
    ]
    .spacing(20)
    .boxed()
}

fn editor_step(vm: &NewProjectVm) -> Element<'_, UiAction> {
    let editors = vm.editors.data().cloned().unwrap_or_default();
    let picker: Element<'_, UiAction> = if editors.is_empty() {
        notice(
            Tone::Warning,
            icons::TRIANGLE_ALERT,
            column![
                text("No Unity Editor is installed.")
                    .size(font::BODY_LARGE)
                    .font(fonts::medium()),
                text("Install an Editor first; this wizard only offers installed versions.")
                    .size(font::BODY)
                    .style(theme::muted_text),
                button("Open Editors", ButtonKind::Secondary)
                    .on_press(UiAction::Navigate(Page::Editors)),
            ]
            .spacing(10)
            .boxed(),
        )
    } else {
        styled_pick_list(
            editors
                .iter()
                .map(|editor| editor.version.clone())
                .collect(),
            Some(vm.form.editor_version.clone()),
            UiAction::NewProjectEditorChanged,
            "Select an installed Editor",
        )
    };

    let architectures = crate::components::segmented(vec![
        (
            "x86_64".to_string(),
            vm.form.architecture == "x86_64",
            UiAction::NewProjectArchitectureChanged("x86_64".to_string()),
        ),
        (
            "arm64".to_string(),
            vm.form.architecture == "arm64",
            UiAction::NewProjectArchitectureChanged("arm64".to_string()),
        ),
    ]);

    column![
        labelled("Editor version", picker),
        labelled("Architecture", architectures),
        row![
            hint(
                "The Editor's own architecture is selected by default. The CLI validates the pair."
            ),
            button("Manage modules", ButtonKind::Ghost).on_press(UiAction::Navigate(Page::Editors)),
        ]
        .spacing(12)
        .align_y(Center),
        issues(vm),
        preflight(vm),
    ]
    .spacing(20)
    .boxed()
}

fn template_step(vm: &NewProjectVm) -> Element<'_, UiAction> {
    let list: Element<'_, UiAction> = if let Some(error) = vm.templates.error() {
        error_text(error)
    } else if let Some(templates) = vm.templates.data() {
        if templates.is_empty() {
            notice(
                Tone::Warning,
                icons::TRIANGLE_ALERT,
                text("No templates are available for this Editor. Enable built-in templates or install the Editor's core templates."),
            )
        } else {
            container(scroll(
                column(
                    templates
                        .iter()
                        .map(|template| template_choice(template, vm))
                        .collect::<Vec<Element<'_, UiAction>>>(),
                )
                .spacing(6)
                .boxed(),
            ))
            .height(Length::Fit.max(260.0))
            .width(Fill)
            .boxed()
        }
    } else {
        loading("Reading templates for this Editor…")
    };

    let selected: Element<'_, UiAction> = match &vm.selected_template {
        Some(detail) => column![
            row![
                text(detail.display_name.as_str())
                    .size(font::BODY_LARGE)
                    .font(fonts::medium()),
                badge(
                    detail
                        .render_pipeline
                        .clone()
                        .unwrap_or_else(|| "Pipeline not reported".to_string()),
                    Tone::Highlight,
                ),
            ]
            .spacing(8)
            .align_y(Center),
            text(detail.description.as_str())
                .size(font::BODY)
                .line_height(1.55)
                .style(theme::muted_text),
        ]
        .spacing(6)
        .boxed(),
        None => hint("Select a template to see its render pipeline and description."),
    };

    column![
        checkbox(
            "Show built-in templates (3D / 2D)",
            vm.form.show_builtin_templates,
            UiAction::NewProjectBuiltinToggled,
        ),
        list,
        selected,
        issues(vm),
    ]
    .spacing(18)
    .boxed()
}

fn template_choice<'a>(template: &'a TemplateRowVm, vm: &'a NewProjectVm) -> Element<'a, UiAction> {
    let selected = template.name == vm.form.template;
    let name = template.name.clone();
    let title = row![
        text(template.display_name.as_str())
            .size(font::BODY_LARGE)
            .font(if selected {
                fonts::semibold()
            } else {
                fonts::regular()
            }),
        if selected {
            badge("selected", Tone::Success)
        } else {
            badge("available", Tone::Neutral)
        },
    ]
    .spacing(8)
    .align_y(Center);

    let mut meta = row![mono(template.name.as_str())]
        .spacing(10)
        .align_y(Center);
    if let Some(pipeline) = &template.pipeline {
        meta = meta.push(badge(pipeline.clone(), Tone::Highlight));
    }

    iced::widget::button(
        container(column![title, meta].spacing(4))
            .padding([10.0, 12.0])
            .width(Fill),
    )
    .width(Fill)
    .padding(0)
    .style(theme::button_row(selected))
    .on_press(UiAction::NewProjectTemplateChanged(name))
    .boxed()
}

fn review_step(vm: &NewProjectVm) -> Element<'_, UiAction> {
    let rows = vec![
        summary_row("Name", vm.form.name.as_str()),
        summary_row("Parent folder", vm.form.parent_dir.as_str()),
        summary_row("Editor", vm.form.editor_version.as_str()),
        summary_row("Architecture", vm.form.architecture.as_str()),
        summary_row("Template", vm.form.template.as_str()),
        summary_row(
            "Open after create",
            if vm.form.open_after_create {
                "Yes"
            } else {
                "No"
            },
        ),
    ];

    column![
        container(divided(rows)).style(theme::card),
        caption("Command preview"),
        command_block(vm.command_preview.as_str()),
        checkbox(
            "Open the project when creation finishes",
            vm.form.open_after_create,
            UiAction::NewProjectOpenToggled,
        ),
        hint("The GUI always passes --no-cloud. Nothing runs until you choose Create project."),
        preflight(vm),
        issues(vm),
    ]
    .spacing(16)
    .boxed()
}

fn result_step(vm: &NewProjectVm) -> Element<'_, UiAction> {
    let mut body = column![].spacing(14);
    if let Some(job) = &vm.job {
        body = body.push(job_block(job));
    }
    if let Some(result) = &vm.result {
        let tone = if result.success {
            Tone::Success
        } else {
            Tone::Warning
        };
        body = body.push(notice(
            tone,
            if result.success {
                icons::CIRCLE_CHECK
            } else {
                icons::TRIANGLE_ALERT
            },
            text(result.summary.as_str())
                .size(font::BODY)
                .line_height(1.55),
        ));
        if let Some(path) = &result.path {
            body = body.push(
                row![
                    mono(path.as_str()),
                    action_tooltip(
                        icon_button(icons::COPY, "Copy path", ButtonKind::Ghost)
                            .padding(crate::components::COMPACT),
                        "Copy path",
                        Some(UiAction::CopyText(path.clone())),
                    ),
                ]
                .spacing(8)
                .align_y(Center)
                .boxed(),
            );
        }
        if !result.failed_steps.is_empty() {
            body = body.push(caption("Failed setup steps"));
            body = body.push(
                divided(
                    result
                        .failed_steps
                        .iter()
                        .map(|step| {
                            text(step.as_str())
                                .size(font::BODY)
                                .style(theme::danger_text)
                                .into()
                        })
                        .collect(),
                )
                .boxed(),
            );
        }
    } else if vm.job.is_none() {
        body = body.push(hint("Waiting for the CLI result…"));
    }

    body.push(issues(vm)).boxed()
}

fn summary_row<'a>(label: &'a str, value: &'a str) -> Element<'a, UiAction> {
    crate::components::list_row(
        row![
            text(label)
                .size(font::SMALL)
                .style(theme::faint_text)
                .width(160),
            text(value)
                .size(font::BODY)
                .style(theme::primary_text)
                .width(Fill),
        ]
        .spacing(12)
        .align_y(Center)
        .boxed(),
    )
}

fn preflight(vm: &NewProjectVm) -> Element<'_, UiAction> {
    match vm.preflight.state {
        NewProjectPreflightState::Checking => loading("Checking the Unity license…"),
        NewProjectPreflightState::Ready => notice(
            Tone::Success,
            icons::CIRCLE_CHECK,
            text("Unity license is active.")
                .size(font::BODY)
                .style(theme::muted_text),
        ),
        NewProjectPreflightState::Blocked => notice(
            Tone::Danger,
            icons::CIRCLE_ALERT,
            text(
                vm.preflight
                    .message
                    .clone()
                    .unwrap_or_else(|| "Project creation is blocked.".to_string()),
            )
            .size(font::BODY)
            .line_height(1.55)
            .style(theme::muted_text),
        ),
        NewProjectPreflightState::Idle => hint("License status has not been read yet."),
    }
}

fn issues(vm: &NewProjectVm) -> Element<'_, UiAction> {
    if vm.issues.is_empty() {
        return space().height(0).boxed();
    }
    notice(
        Tone::Danger,
        icons::CIRCLE_ALERT,
        column(
            vm.issues
                .iter()
                .map(|issue| {
                    text(issue.as_str())
                        .size(font::BODY)
                        .line_height(1.5)
                        .into()
                })
                .collect::<Vec<Element<'_, UiAction>>>(),
        )
        .spacing(4)
        .boxed(),
    )
}

fn job_block(job: &JobVm) -> Element<'_, UiAction> {
    let tone = match job.phase {
        JobPhase::Succeeded => Tone::Success,
        JobPhase::Failed => Tone::Danger,
        JobPhase::Cancelled => Tone::Warning,
        JobPhase::Running => Tone::Neutral,
    };
    let message: Element<'_, UiAction> = match &job.message {
        Some(message) => text(message.as_str())
            .size(font::SMALL)
            .style(theme::muted_text)
            .boxed(),
        None => space().height(0).boxed(),
    };
    let error: Element<'_, UiAction> = match &job.error {
        Some(error) => error_text(error),
        None => space().height(0).boxed(),
    };
    container(
        column![
            row![
                text(job.kind.as_str())
                    .size(font::BODY_LARGE)
                    .font(fonts::medium()),
                space().width(Fill),
                badge(phase_label(job.phase), tone),
            ]
            .align_y(Center),
            command_block(job.command.as_str()),
            iced::widget::progress_bar(0.0..=100.0, job.progress)
                .length(Fill)
                .girth(6.0)
                .style(theme::progress_bar),
            message,
            error,
        ]
        .spacing(10),
    )
    .padding([14.0, 16.0])
    .width(Fill)
    .style(theme::raised)
    .boxed()
}

fn phase_label(phase: JobPhase) -> &'static str {
    match phase {
        JobPhase::Running => "running",
        JobPhase::Succeeded => "succeeded",
        JobPhase::Failed => "failed",
        JobPhase::Cancelled => "cancelled",
    }
}

// ---------------------------------------------------------------------------
// Template authoring

fn template_authoring_modal(vm: &TemplateAuthoringVm) -> Element<'_, UiAction> {
    let pack = vm.mode.is_pack();
    let project_picker: Element<'_, UiAction> = if vm.projects.is_empty() {
        notice(
            Tone::Warning,
            icons::TRIANGLE_ALERT,
            text("Register a Unity project first, on the Projects page.")
                .size(font::BODY)
                .style(theme::muted_text),
        )
    } else {
        styled_pick_list(
            vm.projects.clone(),
            vm.selected_project.clone(),
            UiAction::TemplateAuthoringProjectChanged,
            "Select a registered project",
        )
    };

    let fields = column![
        labelled(
            "Package id",
            text_input("com.myorg.template.game", vm.form.name.as_str())
                .on_input(|value| UiAction::TemplateFieldChanged(TemplateField::Name, value))
                .boxed(),
        ),
        labelled(
            "Display name",
            text_input("My template", vm.form.display_name.as_str())
                .on_input(|value| UiAction::TemplateFieldChanged(TemplateField::DisplayName, value))
                .boxed(),
        ),
        labelled(
            "Description (optional)",
            text_input(
                "What this template starts with",
                vm.form.description.as_str()
            )
            .on_input(|value| UiAction::TemplateFieldChanged(TemplateField::Description, value))
            .boxed(),
        ),
        labelled(
            "Version (optional)",
            text_input("1.0.0", vm.form.version.as_str())
                .on_input(|value| UiAction::TemplateFieldChanged(TemplateField::Version, value))
                .boxed(),
        ),
        labelled(
            if pack {
                "Archive path (.tgz)"
            } else {
                "Output directory"
            },
            text_input(
                if pack {
                    "C:\\templates\\game-template.tgz"
                } else {
                    "C:\\templates"
                },
                vm.form.output.as_str(),
            )
            .on_input(|value| UiAction::TemplateFieldChanged(TemplateField::Output, value))
            .boxed(),
        ),
    ]
    .spacing(16);

    let mut body = column![
        labelled("Source project", project_picker),
        fields,
        if pack {
            checkbox(
                "Replace the archive if it already exists",
                vm.overwrite,
                UiAction::TemplateOverwriteToggled,
            )
            .boxed()
        } else {
            hint("The template is registered in the user template store.")
        },
        hint(if pack {
            "The destination must not be inside the source project."
        } else {
            "The output directory is created if it does not exist."
        }),
    ]
    .spacing(18);

    if !vm.issues.is_empty() {
        body = body.push(notice(
            Tone::Danger,
            icons::CIRCLE_ALERT,
            column(
                vm.issues
                    .iter()
                    .map(|issue| text(issue.as_str()).size(font::BODY).into())
                    .collect::<Vec<Element<'_, UiAction>>>(),
            )
            .spacing(4)
            .boxed(),
        ));
    }

    body = body.push(caption("Command preview"));
    body = body.push(command_block(vm.command_preview.as_str()));

    if let Some(job) = &vm.job {
        body = body.push(job_block(job));
    }
    if let Some(result) = &vm.result {
        body = body.push(notice(
            Tone::Success,
            icons::CIRCLE_CHECK,
            row![
                text(result.as_str())
                    .size(font::MONO)
                    .font(fonts::mono())
                    .width(Fill),
                action_tooltip(
                    icon_button(icons::COPY, "Copy path", ButtonKind::Ghost)
                        .padding(crate::components::COMPACT),
                    "Copy path",
                    Some(UiAction::CopyText(result.clone())),
                ),
            ]
            .spacing(8)
            .align_y(Center)
            .boxed(),
        ));
    }

    let actions = row![
        button("Cancel", ButtonKind::Ghost).on_press(UiAction::CloseModal),
        icon_button(
            if pack { icons::PACKAGE } else { icons::PLUS },
            vm.mode.label(),
            ButtonKind::Primary,
        )
        .on_press_maybe(vm.can_submit.then_some(UiAction::StartTemplateAuthoring)),
    ]
    .spacing(8);

    wide_dialog(
        vm.mode.label(),
        if pack {
            "portable .tgz archive".to_string()
        } else {
            "registered template".to_string()
        },
        body.boxed(),
        actions.boxed(),
    )
}

fn verify_state<'a>(state: &'a LoadState<VerifyResultVm>, show_raw: bool) -> Element<'a, UiAction> {
    match state {
        LoadState::Idle => hint("Verifying this build…"),
        LoadState::Loading { previous } => match previous {
            Some(result) => column![
                loading("Checking files and modules…"),
                verify_ready(result, show_raw)
            ]
            .spacing(12)
            .boxed(),
            None => loading("Checking files and modules…"),
        },
        LoadState::Failed { error, .. } => error_text(error),
        LoadState::Ready(result) => verify_ready(result, show_raw),
    }
}

fn verify_ready(result: &VerifyResultVm, show_raw: bool) -> Element<'_, UiAction> {
    let summary = if result.ok {
        status_line("All checks passed", Tone::Success, icons::CIRCLE_CHECK)
    } else if result.failed_count == 0 {
        status_line(
            "The CLI reported the verify as failed",
            Tone::Danger,
            icons::CIRCLE_X,
        )
    } else {
        status_line(
            format!(
                "{} check{} failed",
                result.failed_count,
                if result.failed_count == 1 { "" } else { "s" }
            ),
            Tone::Danger,
            icons::CIRCLE_X,
        )
    };

    let mut body = column![summary].spacing(14);

    if result.checks.is_empty() {
        body = body.push(hint("The CLI reported no components."));
    } else {
        body = body.push(
            container(scroll(
                divided(
                    result
                        .checks
                        .iter()
                        .map(verify_check_row)
                        .collect::<Vec<_>>(),
                )
                .boxed(),
            ))
            .height(Length::Fit.max(300.0))
            .width(Fill)
            .style(theme::outline)
            .boxed(),
        );
    }

    if let Some(command) = &result.repair_command {
        body = body.push(notice(
            Tone::Info,
            icons::TERMINAL,
            column![
                text("The CLI named this repair command; the app never runs it for you.")
                    .size(font::BODY)
                    .style(theme::muted_text),
                command_block(command.as_str()),
            ]
            .spacing(6)
            .boxed(),
        ));
    }

    if !result.ok && show_raw {
        body = body.push(caption("Raw log"));
        body = body.push(
            container(scroll(
                text(result.raw.as_str())
                    .size(font::MONO)
                    .font(fonts::mono()),
            ))
            .height(Length::Fit.max(220.0))
            .width(Fill)
            .padding(12)
            .style(theme::outline)
            .boxed(),
        );
    }

    body.boxed()
}

fn verify_check_row(check: &VerifyCheckVm) -> Element<'_, UiAction> {
    let tone = check_status_tone(check.status);
    let mut details = column![].spacing(4);
    if !check.kind.trim().is_empty() {
        details = details.push(hint(check.kind.as_str()));
    }
    if check.status == CheckStatus::Fail {
        if let Some(path) = &check.path {
            details = details.push(mono(path.as_str()));
        }
        if let Some(command) = &check.repair_command {
            details = details.push(
                row![
                    mono_wrapping(command.as_str()),
                    action_tooltip(
                        icon_button(icons::COPY, "Copy command", ButtonKind::Ghost)
                            .padding(COMPACT),
                        "Copy command",
                        Some(UiAction::CopyText(command.clone())),
                    ),
                ]
                .spacing(8)
                .align_y(Center)
                .boxed(),
            );
        }
    }

    container(
        row![
            badge(check_status_label(check.status), tone),
            column![
                text(check.component.as_str()).size(font::BODY_LARGE),
                details
            ]
            .spacing(4)
            .width(Fill),
        ]
        .spacing(12)
        .align_y(iced::Alignment::Start),
    )
    .padding([10.0, 0.0])
    .width(Fill)
    .boxed()
}

/// Confirm `unity self-update --rollback`. The dialog names exactly what is
/// restored and never carries a target, channel, changelog, check or dry-run
/// flag, because beta.17 refuses that combination with `BAD_ARGS`.
fn rollback_cli_modal(vm: &RollbackCliVm) -> Element<'_, UiAction> {
    let mut body = column![
        notice(
            Tone::Warning,
            icons::TRIANGLE_ALERT,
            column![
                text(format!("Restore {}.", vm.restore_label))
                    .size(font::BODY_LARGE)
                    .font(fonts::medium()),
                text("The CLI replaces its current binary with the kept one. Open Editors and running jobs keep their files, but the command line changes immediately.")
                    .size(font::BODY)
                    .line_height(1.5)
                    .style(theme::muted_text),
            ]
            .spacing(6)
            .boxed(),
        ),
        labelled(
            "Kept version (leave empty for the most recent)",
            text_input("e.g. 1.0.0-beta.16", &vm.version_input)
                .on_input(UiAction::CliRollbackVersionChanged)
                .boxed(),
        ),
        row![
            checkbox(
                format!("I understand the CLI will restore {}.", vm.restore_label),
                vm.confirmed,
                UiAction::CliRollbackConfirmed,
            )
            .width(Fill),
        ],
        hint("Exact command"),
        command_block(vm.command.as_str()),
        hint("Rollback is never combined with --check, --changelog, --target, --channel or --dry-run."),
    ]
    .spacing(18);

    if vm.job_running {
        body = body.push(notice(
            Tone::Info,
            icons::LOADER,
            text("Rolling back… the job card shows the live log and Cancel.")
                .size(font::BODY)
                .style(theme::muted_text),
        ));
    }

    if let Some(error) = &vm.error {
        body = body.push(error_text(error));
    }

    let actions = row![
        button("Cancel", ButtonKind::Ghost).on_press(UiAction::CloseModal),
        icon_button(icons::CIRCLE_ARROW_UP, "Roll back", ButtonKind::Danger)
            .on_press_maybe(vm.can_rollback.then_some(UiAction::StartCliRollback)),
    ]
    .spacing(8);

    dialog(
        "Roll back the Unity CLI",
        "A rollback restores a binary the CLI kept from a previous update.",
        body.boxed(),
        actions.boxed(),
    )
}

fn migration_scope_options(vm: &SkillMigrationVm) -> Vec<(String, bool, Option<UiAction>)> {
    let enabled = !vm.job_running;
    vec![
        (
            SkillScopeVm::Project.label().to_string(),
            vm.scope == SkillScopeVm::Project,
            (enabled && vm.project_scope_available)
                .then_some(UiAction::SkillMigrationScopeChanged(SkillScopeVm::Project)),
        ),
        (
            SkillScopeVm::User.label().to_string(),
            vm.scope == SkillScopeVm::User,
            enabled.then_some(UiAction::SkillMigrationScopeChanged(SkillScopeVm::User)),
        ),
    ]
}

fn skill_migration_modal(vm: &SkillMigrationVm) -> Element<'_, UiAction> {
    let mut header = row![
        mono(vm.source_name.as_str()),
        badge(vm.source_scope.label(), Tone::Neutral),
    ]
    .spacing(8)
    .align_y(Center);
    if vm.pinned {
        header = header.push(badge("pinned", Tone::Info));
    }
    if !vm.version.trim().is_empty() {
        header = header.push(mono(vm.version.as_str()));
    }
    if !vm.source_agents.is_empty() {
        header = header.push(hint(format!(
            "Current agents: {}",
            vm.source_agents.join(", ")
        )));
    }

    let mut source = column![header.boxed(), mono_wrapping(vm.source_path.as_str())]
        .spacing(6)
        .width(Fill);
    if let Some(repository) = &vm.repository {
        source = source.push(hint(format!("GitHub source: github.com/{repository}")));
    } else if vm.github_backed {
        source = source.push(hint("GitHub source metadata is unavailable."));
    } else {
        source = source.push(hint(
            "Local skill directory: the migration copies it with `--from-local`.",
        ));
    }

    let agent_picker: Element<'_, UiAction> = if vm.job_running {
        pick_list(
            Some(vm.agent.clone()),
            vm.agent_options.clone(),
            |option: &String| option.clone(),
        )
        .text_size(ui::font_size(font::BODY))
        .font(fonts::regular())
        .padding(PICK_LIST_PADDING)
        .handle(icons::pick_list_handle(font::ICON_SMALL))
        .style(theme::pick_list)
        .menu_style(theme::menu)
        .width(Fill)
        .placeholder("Select target agent")
        .boxed()
    } else {
        styled_pick_list(
            vm.agent_options.clone(),
            Some(vm.agent.clone()),
            UiAction::SkillMigrationAgentChanged,
            "Select target agent",
        )
    };

    let mut body = column![
        source.boxed(),
        labelled("Target agent", agent_picker),
        hint("`universal` installs into the cross-agent `.agents/skills` folder recommended for every compatible agent."),
        labelled(
            "Target scope",
            crate::components::segmented_maybe(migration_scope_options(vm)),
        ),
    ]
    .spacing(14)
    .width(Fill);
    if let Some(path) = &vm.project_scope_path {
        body = body.push(hint(format!("Selected project root: {path}")));
    }
    if let Some(note) = &vm.project_scope_note {
        body = body.push(hint(note.as_str()));
    }
    let force_control: Element<'_, UiAction> = if vm.job_running {
        iced::widget::checkbox(vm.force)
            .label("Replace existing copies (--force)")
            .size(16)
            .spacing(12)
            .text_size(ui::font_size(font::BODY))
            .font(fonts::regular())
            .style(theme::checkbox)
            .boxed()
    } else {
        checkbox(
            "Replace existing copies (--force)",
            vm.force,
            UiAction::SkillMigrationForceToggled,
        )
        .boxed()
    };
    body = body.push(force_control);
    body = body.push(hint("Exact command:"));
    body = body.push(command_block(vm.command.as_str()));

    if vm.job_running {
        body = body.push(notice(
            Tone::Info,
            icons::LOADER,
            text("Migrating… the job card shows the live log and Cancel.")
                .size(font::BODY)
                .style(theme::muted_text),
        ));
    }
    if let Some(error) = &vm.error {
        body = body.push(error_text(error));
    }

    let actions = row![
        button("Cancel", ButtonKind::Ghost)
            .on_press_maybe((!vm.job_running).then_some(UiAction::CloseSkillMigration)),
        button("Apply migration", ButtonKind::Primary)
            .on_press_maybe(vm.can_apply.then_some(UiAction::ApplySkillMigration)),
    ]
    .spacing(8);

    dialog_sized(
        WIDE_DIALOG_WIDTH,
        "Migrate or install skill to an agent",
        "Runs `gh skill install` for the target agent and scope. The old copy is kept until you confirm otherwise after the job succeeds.",
        body.boxed(),
        actions.boxed(),
    )
}

fn confirm_skill_removal_modal(vm: &ConfirmSkillRemovalVm) -> Element<'_, UiAction> {
    let mut body = column![
        notice(
            Tone::Warning,
            icons::TRIANGLE_ALERT,
            text(format!(
                "{} is now installed for {} ({} scope). The old copy at the path below still exists.",
                vm.skill_name,
                vm.target_agent,
                vm.target_scope.label().to_lowercase()
            ))
            .size(font::BODY)
            .line_height(1.5)
            .style(theme::muted_text),
        ),
        mono_wrapping(vm.source_path.as_str()),
        hint("Removing deletes the old skill directory from disk. Nothing is deleted until you click Remove old copy."),
    ]
    .spacing(16)
    .width(Fill);

    if vm.job_running {
        body = body.push(hint(
            "Wait for the running job to finish before removing files.",
        ));
    }
    if let Some(error) = &vm.error {
        body = body.push(error_text(error));
    }

    let actions = row![
        button("Keep both", ButtonKind::Secondary).on_press(UiAction::KeepSkillRemoval),
        button("Remove old copy", ButtonKind::Danger)
            .on_press_maybe(vm.can_remove.then_some(UiAction::ConfirmSkillRemoval)),
    ]
    .spacing(8);

    dialog(
        "Remove the old skill copy?",
        vm.skill_name.as_str(),
        body.boxed(),
        actions.boxed(),
    )
}

fn status_line(label: impl Into<String>, tone: Tone, glyph: char) -> Element<'static, UiAction> {
    row![
        icon(glyph, font::ICON_SMALL).style(theme::tone_text(tone)),
        text(label.into())
            .size(font::BODY_LARGE)
            .font(fonts::medium()),
    ]
    .spacing(8)
    .align_y(Center)
    .boxed()
}

fn check_status_tone(status: CheckStatus) -> Tone {
    match status {
        CheckStatus::Pass => Tone::Success,
        CheckStatus::Warn => Tone::Warning,
        CheckStatus::Fail => Tone::Danger,
        CheckStatus::Info => Tone::Info,
        CheckStatus::Unknown => Tone::Neutral,
    }
}

fn check_status_label(status: CheckStatus) -> &'static str {
    match status {
        CheckStatus::Pass => "pass",
        CheckStatus::Warn => "warn",
        CheckStatus::Fail => "fail",
        CheckStatus::Info => "info",
        CheckStatus::Unknown => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_scope_disables_project_without_a_git_root() {
        let base = SkillMigrationVm {
            source_name: "gh".to_string(),
            source_path: "/home/ada/.config/opencode/skills/gh".to_string(),
            source_scope: SkillScopeVm::User,
            source_agents: vec!["opencode".to_string()],
            github_backed: true,
            repository: Some("cli/cli".to_string()),
            version: "v2.106.1".to_string(),
            pinned: false,
            agent: "universal".to_string(),
            agent_options: vec!["universal".to_string(), "opencode".to_string()],
            scope: SkillScopeVm::User,
            project_scope_available: false,
            project_scope_path: None,
            project_scope_note: Some("Select a project".to_string()),
            force: false,
            command: "gh skill install cli/cli gh@v2.106.1 --agent universal --scope user"
                .to_string(),
            can_apply: true,
            job_running: false,
            error: None,
        };
        let unavailable = migration_scope_options(&base);
        assert!(unavailable[0].2.is_none());
        assert!(unavailable[1].1);
        assert!(unavailable[1].2.is_some());

        let mut available = base;
        available.scope = SkillScopeVm::Project;
        available.project_scope_available = true;
        let enabled = migration_scope_options(&available);
        assert!(enabled[0].1);
        assert!(enabled[0].2.is_some());

        let mut running = available;
        running.job_running = true;
        let blocked = migration_scope_options(&running);
        assert!(blocked.iter().all(|option| option.2.is_none()));
    }
}
