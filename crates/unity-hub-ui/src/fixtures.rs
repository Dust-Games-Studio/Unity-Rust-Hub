//! Deterministic view models for the design gallery and UI tests.
//!
//! These fixtures never touch the CLI or the controller. They are the contract
//! surface a designer can review without a Unity installation.

use unity_hub_model::{
    ArchitectureOptionVm, BadgeVm, BreakingChangeVm, ChangelogDataVm, ChangelogEntryVm,
    ChangelogSectionVm, ChangelogVm, CheckStatus, CliChangelogVm, CliConnectionVm, CliUpdateFlowVm,
    ConfirmSkillRemovalVm, DiagnoseReportVm, DiagnoseTopic, DiagnosticsVm, DocsScopeVm,
    DoctorCheckVm, DoctorVm, EditorModulesVm, EditorRowVm, EditorsVm, EntryDocsVm, EnvironmentVm,
    ErrorActionKind, ErrorActionVm, InstallAdvancedVm, InstallCliVm, InstallEditorVm, JobPhase,
    JobVm, LicenseRowVm, LicenseVm, LoadState, ModalVm, ModuleOptionVm, NewProjectEditorVm,
    NewProjectPreflightState, NewProjectPreflightVm, NewProjectResultVm, NewProjectStep,
    NewProjectVm, NotificationActionState, NotificationVm, Page, PageVm, ProcessMetricsVm,
    ProcessRowVm, ProcessTreeNodeVm, ProcessesVm, ProjectRowVm, ProjectsVm, ProxyVm,
    PruneCandidateVm, PruneEditorsVm, PruneReportVm, ReleaseRowVm, RemoveProjectVm, RollbackCliVm,
    SectionKind, SettingsVm, ShellVm, SkillExportVm, SkillInstallFormVm, SkillMigrationVm,
    SkillProjectOptionVm, SkillProjectVm, SkillRowVm, SkillScopeVm, SkillsVm,
    TemplateAuthoringMode, TemplateAuthoringVm, TemplateDetailVm, TemplateFormVm,
    TemplateKindFilter, TemplateRowVm, TemplatesVm, TextScaleOptionVm, ToastVm, Tone,
    ToolAuthInfoVm, ToolAuthRowVm, ToolAuthVm, ToolBreakingVm, ToolCardVm, ToolCommandKindVm,
    ToolId, ToolIdentityVm, ToolNoteSectionVm, ToolNotesVm, ToolReleaseNotesVm, ToolUpdateInfoVm,
    ToolUpdateModalVm, ToolUpdateVm, ToolchainVm, UiError, UpgradeCloudChoice, UpgradeProjectVm,
    VerifyCheckVm, VerifyEditorVm, VerifyResultVm, ViewModel,
};

pub struct Fixture {
    pub name: &'static str,
    pub view_model: ViewModel,
}

pub fn all() -> Vec<Fixture> {
    vec![
        Fixture {
            name: "Toolchain · three tools",
            view_model: toolchain(),
        },
        Fixture {
            name: "Toolchain · Unity missing",
            view_model: toolchain_unity_missing(),
        },
        Fixture {
            name: "Toolchain · one missing",
            view_model: toolchain_one_missing(),
        },
        Fixture {
            name: "Toolchain · update available",
            view_model: toolchain_update_available(),
        },
        Fixture {
            name: "Toolchain · Unity update flow and license",
            view_model: toolchain_unity_flow(),
        },
        Fixture {
            name: "Toolchain · up to date with release link",
            view_model: toolchain_up_to_date_release_link(),
        },
        Fixture {
            name: "Toolchain · auth attention",
            view_model: toolchain_auth_attention(),
        },
        Fixture {
            name: "Toolchain · loading",
            view_model: toolchain_loading(),
        },
        Fixture {
            name: "Toolchain · load error",
            view_model: toolchain_load_error(),
        },
        Fixture {
            name: "Error · actionable (retry)",
            view_model: error_actionable(),
        },
        Fixture {
            name: "Error · unknown code",
            view_model: error_unknown_code(),
        },
        Fixture {
            name: "Advisory · CLI update",
            view_model: advisory_update(),
        },
        Fixture {
            name: "Advisory · plugin beta warning",
            view_model: advisory_plugin_beta(),
        },
        Fixture {
            name: "Advisory · unknown code",
            view_model: advisory_unknown(),
        },
        Fixture {
            name: "Advisory · dismissed",
            view_model: advisory_dismissed(),
        },
        Fixture {
            name: "Editors",
            view_model: editors(),
        },
        Fixture {
            name: "Editors · two builds of one version",
            view_model: editors_two_builds(),
        },
        Fixture {
            name: "Editors · default cleared",
            view_model: editors_default_cleared(),
        },
        Fixture {
            name: "Editors · advanced install options",
            view_model: editors_advanced(),
        },
        Fixture {
            name: "Editors · resume offered",
            view_model: editors_resume_offered(),
        },
        Fixture {
            name: "Editors · download-only finished",
            view_model: editors_download_only_done(),
        },
        Fixture {
            name: "Editors · loading",
            view_model: editors_loading(),
        },
        Fixture {
            name: "Editors · empty",
            view_model: editors_empty(),
        },
        Fixture {
            name: "Editors · error",
            view_model: editors_error(),
        },
        Fixture {
            name: "Projects",
            view_model: projects(),
        },
        Fixture {
            name: "Projects · loading",
            view_model: projects_loading(),
        },
        Fixture {
            name: "Projects · empty",
            view_model: projects_empty(),
        },
        Fixture {
            name: "Projects · error",
            view_model: projects_error(),
        },
        Fixture {
            name: "Projects · missing folder",
            view_model: projects_missing_folder(),
        },
        Fixture {
            name: "Templates",
            view_model: templates(),
        },
        Fixture {
            name: "Templates · empty",
            view_model: templates_empty(),
        },
        Fixture {
            name: "Templates · loading",
            view_model: templates_loading(),
        },
        Fixture {
            name: "Templates · error",
            view_model: templates_error(),
        },
        Fixture {
            name: "Templates · detail loading",
            view_model: templates_detail_loading(),
        },
        Fixture {
            name: "Templates · detail error",
            view_model: templates_detail_error(),
        },
        Fixture {
            name: "Processes",
            view_model: processes(),
        },
        Fixture {
            name: "Processes · loading",
            view_model: processes_loading(),
        },
        Fixture {
            name: "Processes · empty",
            view_model: processes_empty(),
        },
        Fixture {
            name: "Processes · error",
            view_model: processes_error(),
        },
        Fixture {
            name: "Processes · unreachable",
            view_model: processes_unreachable(),
        },
        Fixture {
            name: "Processes · metrics unknown",
            view_model: processes_metrics_unknown(),
        },
        Fixture {
            name: "New project · blocked",
            view_model: new_project_blocked(),
        },
        Fixture {
            name: "New project · details",
            view_model: new_project(NewProjectStep::Details),
        },
        Fixture {
            name: "New project · editor",
            view_model: new_project(NewProjectStep::Editor),
        },
        Fixture {
            name: "New project · template",
            view_model: new_project(NewProjectStep::Template),
        },
        Fixture {
            name: "New project · review",
            view_model: new_project(NewProjectStep::Review),
        },
        Fixture {
            name: "New project · result",
            view_model: new_project(NewProjectStep::Result),
        },
        Fixture {
            name: "New project · partial",
            view_model: new_project_partial(),
        },
        Fixture {
            name: "Modal · template create",
            view_model: template_authoring(TemplateAuthoringMode::Create, false),
        },
        Fixture {
            name: "Modal · template pack",
            view_model: template_authoring(TemplateAuthoringMode::Pack, true),
        },
        Fixture {
            name: "Skills",
            view_model: skills(),
        },
        Fixture {
            name: "Skills · empty",
            view_model: skills_empty(),
        },
        Fixture {
            name: "Skills · installed",
            view_model: skills_installed(),
        },
        Fixture {
            name: "Skills · project scope unavailable",
            view_model: skills_project_unavailable(),
        },
        Fixture {
            name: "Skills · no project selected",
            view_model: skills_no_project(),
        },
        Fixture {
            name: "Skills · project not a git repo",
            view_model: skills_project_not_git(),
        },
        Fixture {
            name: "Skills · job running",
            view_model: skills_job_running(),
        },
        Fixture {
            name: "Skills · loading",
            view_model: skills_loading(),
        },
        Fixture {
            name: "Skills · error",
            view_model: skills_error(),
        },
        Fixture {
            name: "Diagnostics",
            view_model: diagnostics(),
        },
        Fixture {
            name: "Diagnostics · not loaded",
            view_model: diagnostics_idle(),
        },
        Fixture {
            name: "Diagnostics · doctor not run",
            view_model: diagnostics_doctor_not_run(),
        },
        Fixture {
            name: "Diagnostics · loading",
            view_model: diagnostics_loading(),
        },
        Fixture {
            name: "Diagnostics · partial failure",
            view_model: diagnostics_partial_failure(),
        },
        Fixture {
            name: "Diagnostics · fully failed",
            view_model: diagnostics_failed(),
        },
        Fixture {
            name: "Changelog",
            view_model: changelog(),
        },
        Fixture {
            name: "Changelog · not loaded",
            view_model: changelog_not_loaded(),
        },
        Fixture {
            name: "Changelog · loading",
            view_model: changelog_loading(),
        },
        Fixture {
            name: "Changelog · empty",
            view_model: changelog_empty(),
        },
        Fixture {
            name: "Changelog · error",
            view_model: changelog_error(),
        },
        Fixture {
            name: "Changelog · filter on",
            view_model: changelog_filtered(),
        },
        Fixture {
            name: "Changelog · docs action",
            view_model: changelog_docs_action(),
        },
        Fixture {
            name: "Changelog · docs failure",
            view_model: changelog_docs_failure(),
        },
        Fixture {
            name: "Settings",
            view_model: settings(),
        },
        Fixture {
            name: "Modal · install CLI",
            view_model: install_cli_modal(),
        },
        Fixture {
            name: "Modal · Editor modules",
            view_model: editor_modules_modal(),
        },
        Fixture {
            name: "Modal · project upgrade",
            view_model: upgrade_modal(),
        },
        Fixture {
            name: "Modal · remove project",
            view_model: remove_modal(),
        },
        Fixture {
            name: "Modal · project upgrade (two builds)",
            view_model: upgrade_modal_two_builds(),
        },
        Fixture {
            name: "Modal · project upgrade (cloud choice)",
            view_model: upgrade_modal_cloud_choice(),
        },
        Fixture {
            name: "Modal · prune candidates",
            view_model: prune_modal(),
        },
        Fixture {
            name: "Modal · prune loading",
            view_model: prune_modal_loading(),
        },
        Fixture {
            name: "Modal · prune rescanning",
            view_model: prune_modal_rescanning(),
        },
        Fixture {
            name: "Modal · prune failed",
            view_model: prune_modal_failed(),
        },
        Fixture {
            name: "Modal · prune empty",
            view_model: prune_modal_empty(),
        },
        Fixture {
            name: "Modal · prune confirm",
            view_model: prune_modal_confirmed(),
        },
        Fixture {
            name: "Modal · prune remove missing",
            view_model: prune_modal_missing(),
        },
        Fixture {
            name: "Modal · prune running",
            view_model: prune_modal_running(),
        },
        Fixture {
            name: "Modal · prune force offer",
            view_model: prune_modal_force_offer(),
        },
        Fixture {
            name: "Modal · verify results",
            view_model: verify_modal(),
        },
        Fixture {
            name: "Modal · verify loading",
            view_model: verify_modal_loading(),
        },
        Fixture {
            name: "Modal · verify all passed",
            view_model: verify_modal_all_passed(),
        },
        Fixture {
            name: "Modal · verify failed read",
            view_model: verify_modal_failed_read(),
        },
        Fixture {
            name: "Modal · CLI rollback",
            view_model: rollback_modal(),
        },
        Fixture {
            name: "Modal · CLI rollback BAD_ARGS",
            view_model: rollback_modal_bad_args(),
        },
        Fixture {
            name: "Modal · skill migration",
            view_model: skills_migration_modal(),
        },
        Fixture {
            name: "Modal · skill migration (local)",
            view_model: skills_migration_modal_local(),
        },
        Fixture {
            name: "Modal · skill migration running",
            view_model: skills_migration_modal_running(),
        },
        Fixture {
            name: "Modal · confirm skill removal",
            view_model: skills_confirm_removal_modal(),
        },
        Fixture {
            name: "Toolchain update · breaking changes",
            view_model: tool_update_breaking(),
        },
        Fixture {
            name: "Toolchain update · copy-only method",
            view_model: tool_update_copy_only(),
        },
        Fixture {
            name: "Toolchain update · notes error",
            view_model: tool_update_notes_error(),
        },
        Fixture {
            name: "Toolchain update · raw fallback",
            view_model: tool_update_raw_fallback(),
        },
        Fixture {
            name: "Toolchain update · running",
            view_model: tool_update_running(),
        },
        Fixture {
            name: "Job · running",
            view_model: job_running(),
        },
        Fixture {
            name: "Job · running long log",
            view_model: job_running_long_log(),
        },
        Fixture {
            name: "Job · failed",
            view_model: job_failed(),
        },
        Fixture {
            name: "Notifications · rail unread",
            view_model: notifications_rail_unread(),
        },
        Fixture {
            name: "Notifications · rail empty",
            view_model: notifications_rail_empty(),
        },
        Fixture {
            name: "Notifications · rail overflow",
            view_model: notifications_rail_overflow(),
        },
        Fixture {
            name: "Notifications · dismissed",
            view_model: notifications_dismissed(),
        },
        Fixture {
            name: "Notifications · toast",
            view_model: notifications_toast(),
        },
        Fixture {
            name: "Notifications · long message",
            view_model: notifications_long_message(),
        },
        Fixture {
            name: "Notification · action available",
            view_model: notification_action_available(),
        },
        Fixture {
            name: "Notification · confirming",
            view_model: notification_confirming(),
        },
        Fixture {
            name: "Notification · running",
            view_model: notification_running(),
        },
        Fixture {
            name: "Notification · failed",
            view_model: notification_failed(),
        },
        Fixture {
            name: "Notifications · job-stream advisory",
            view_model: notifications_job_stream_advisory(),
        },
    ]
}

fn shell(page: Page) -> ShellVm {
    ShellVm {
        page,
        cli: CliConnectionVm::Connected {
            version: Some("1.0.0".to_string()),
        },
        notifications: Vec::new(),
        unread: 0,
        rail_open: false,
        toast: None,
        job: None,
        update_available: false,
    }
}

fn base(page: Page, page_vm: PageVm) -> ViewModel {
    ViewModel {
        shell: shell(page),
        page: page_vm,
        modal: None,
        text_scale: 1.0,
    }
}

fn update_flow_idle() -> CliUpdateFlowVm {
    CliUpdateFlowVm {
        channel: "beta".to_string(),
        channel_options: vec!["stable".to_string(), "beta".to_string()],
        target_input: String::new(),
        changelog: LoadState::Idle,
        dry_run: LoadState::Idle,
        changelog_command: "unity self-update --changelog --format json".to_string(),
        apply_command: "unity self-update --yes --format ndjson".to_string(),
        rollback_command: "unity self-update --rollback --yes --format ndjson".to_string(),
        can_apply: false,
        apply_blocked_reason: Some(
            "Load the target release notes before applying the update.".to_string(),
        ),
    }
}

fn update_flow_ready() -> CliUpdateFlowVm {
    CliUpdateFlowVm {
        target_input: "1.0.0-beta.18".to_string(),
        changelog: LoadState::Ready(CliChangelogVm {
            version: "1.0.0-beta.18".to_string(),
            text: "## Added\n\n- `unity self-update --rollback` restores a kept CLI version.\n- `unity install --download-only` reports the download folder and registers no Editor.\n\n## Changed\n\n- `--rollback` refuses `--dry-run`, `--check`, `--changelog`, `--target` and `--channel` with `BAD_ARGS`."
                .to_string(),
        }),
        dry_run: LoadState::Ready(
            "{\n  \"currentVersion\": \"1.0.0-beta.17\",\n  \"targetVersion\": \"1.0.0-beta.18\",\n  \"channel\": \"beta\",\n  \"dryRun\": true\n}"
                .to_string(),
        ),
        can_apply: true,
        apply_blocked_reason: None,
        ..update_flow_idle()
    }
}

fn tool_path(id: ToolId) -> &'static str {
    match id {
        ToolId::Unity => "/home/ada/.local/bin/unity",
        ToolId::YouTrack => "/usr/bin/youtrack",
        ToolId::GitHub => "/usr/bin/gh",
    }
}

fn installed_identity(id: ToolId, version: &str) -> ToolIdentityVm {
    let unity = id == ToolId::Unity;
    ToolIdentityVm {
        installed: true,
        path: Some(tool_path(id).to_string()),
        version: Some(version.to_string()),
        channel: None,
        detail: None,
        version_error: None,
        install_path: unity.then(|| "/home/ada/Unity/Editors".to_string()),
        platform: unity.then(|| "linux x86_64".to_string()),
        runtime: unity.then(|| "rust 1.99".to_string()),
        build_date: unity.then(|| "Nov 13, 2026".to_string()),
    }
}

fn signed_in_account(id: ToolId) -> ToolAuthRowVm {
    let (host, login, detail) = match id {
        ToolId::Unity => (
            "unity.com",
            "ada@example.com",
            Some("Unity Pro license active"),
        ),
        ToolId::YouTrack => (
            "youtrack.example.com",
            "ada",
            Some("Default YouTrack connection"),
        ),
        ToolId::GitHub => ("github.com", "ada", None),
    };

    ToolAuthRowVm {
        host: host.to_string(),
        login: login.to_string(),
        active: true,
        status: "authenticated".to_string(),
        tone: Tone::Success,
        detail: detail.map(str::to_string),
    }
}

fn tool_auth(accounts: Vec<ToolAuthRowVm>) -> ToolAuthVm {
    ToolAuthVm {
        state: LoadState::Ready(ToolAuthInfoVm {
            configured: !accounts.is_empty(),
            accounts,
        }),
    }
}

fn up_to_date_update(latest: &str) -> ToolUpdateVm {
    ToolUpdateVm {
        state: LoadState::Ready(ToolUpdateInfoVm::UpToDate {
            latest: latest.to_string(),
            release_url: None,
        }),
        can_review: true,
        review_label: "Review latest notes".to_string(),
    }
}

/// The gh shape: its own check names the newest release even when the machine
/// is current, so an up-to-date card can still offer the release page.
fn up_to_date_update_with_link(latest: &str, url: &str) -> ToolUpdateVm {
    ToolUpdateVm {
        state: LoadState::Ready(ToolUpdateInfoVm::UpToDate {
            latest: latest.to_string(),
            release_url: Some(url.to_string()),
        }),
        can_review: true,
        review_label: "Review latest notes".to_string(),
    }
}

fn available_update(current: &str, latest: &str) -> ToolUpdateVm {
    ToolUpdateVm {
        state: LoadState::Ready(ToolUpdateInfoVm::Available {
            current: current.to_string(),
            latest: latest.to_string(),
            release_url: None,
        }),
        can_review: true,
        review_label: "Review update".to_string(),
    }
}

fn tool_card(
    id: ToolId,
    name: &str,
    summary: &str,
    version: &str,
    sign_in_command: &str,
) -> ToolCardVm {
    ToolCardVm {
        id,
        name: name.to_string(),
        summary: summary.to_string(),
        identity: LoadState::Ready(installed_identity(id, version)),
        update: up_to_date_update(version),
        auth: tool_auth(vec![signed_in_account(id)]),
        release_url: None,
        install_command: None,
        sign_in_command: sign_in_command.to_string(),
    }
}

fn tool_cards() -> Vec<ToolCardVm> {
    vec![
        tool_card(
            ToolId::Unity,
            "Unity CLI",
            "The Unity CLI this Hub drives: editors, projects, templates, and skills.",
            "1.0.0",
            "unity auth login",
        ),
        tool_card(
            ToolId::YouTrack,
            "YouTrack CLI",
            "The issue-tracking companion the Unity CLI shells out to.",
            "2026.1.1",
            "youtrack auth login",
        ),
        tool_card(
            ToolId::GitHub,
            "GitHub CLI",
            "Reads release notes and sign-in state for companion updates.",
            "2.106.0",
            "gh auth login",
        ),
    ]
}

fn toolchain_vm(tools: Vec<ToolCardVm>) -> ToolchainVm {
    let installed = tools
        .iter()
        .filter(|card| card.identity.data().is_some_and(|row| row.installed))
        .count();
    let updates = tools
        .iter()
        .filter(|card| {
            matches!(
                card.update.state.data(),
                Some(ToolUpdateInfoVm::Available { .. })
            )
        })
        .count();
    let auth_attention = tools
        .iter()
        .filter(|card| {
            card.auth.state.data().is_some_and(|info| {
                info.accounts
                    .iter()
                    .any(|row| row.tone == Tone::Warning || row.tone == Tone::Danger)
            })
        })
        .count();

    ToolchainVm {
        tools,
        installed,
        updates,
        auth_attention,
        job_running: false,
        unity_update_flow: update_flow_idle(),
        license: LoadState::Ready(LicenseVm::Ready {
            active: true,
            licenses: vec![LicenseRowVm {
                product: "Unity Pro".to_string(),
                kind: "subscription".to_string(),
            }],
        }),
    }
}

fn toolchain() -> ViewModel {
    let mut tools = tool_cards();
    if let LoadState::Ready(identity) = &mut tools[0].identity {
        identity.channel = Some("stable".to_string());
        identity.detail = Some("Resolved from PATH".to_string());
    }

    base(Page::Toolchain, PageVm::Toolchain(toolchain_vm(tools)))
}

fn toolchain_unity_missing() -> ViewModel {
    let mut tools = tool_cards();
    tools[0].identity = LoadState::Ready(ToolIdentityVm {
        installed: false,
        ..Default::default()
    });
    tools[0].install_command = None;
    tools[0].update = ToolUpdateVm {
        state: LoadState::Idle,
        can_review: false,
        review_label: "No update check yet".to_string(),
    };
    tools[0].auth = ToolAuthVm {
        state: LoadState::Idle,
    };
    base(Page::Toolchain, PageVm::Toolchain(toolchain_vm(tools)))
}

fn toolchain_one_missing() -> ViewModel {
    let mut tools = tool_cards();
    tools[1].identity = LoadState::Ready(ToolIdentityVm {
        installed: false,
        ..Default::default()
    });
    tools[1].install_command =
        Some("curl -fsSL https://jb.gg/youtrack-cli/install | bash".to_string());
    // The controller never reads a missing tool's network rows, so both stay
    // Idle: no not-configured answer, no sign-in error, nothing to retry.
    tools[1].update = ToolUpdateVm {
        state: LoadState::Idle,
        can_review: false,
        review_label: "No update check yet".to_string(),
    };
    tools[1].auth = ToolAuthVm {
        state: LoadState::Idle,
    };

    base(Page::Toolchain, PageVm::Toolchain(toolchain_vm(tools)))
}

fn toolchain_update_available() -> ViewModel {
    let mut tools = tool_cards();
    tools[2].update = available_update("2.106.0", "2.106.1");
    tools[2].release_url = Some("https://github.com/cli/cli/releases".to_string());

    let mut vm = base(Page::Toolchain, PageVm::Toolchain(toolchain_vm(tools)));
    vm.shell.update_available = true;
    vm
}

fn toolchain_unity_flow() -> ViewModel {
    let mut vm = toolchain();
    if let PageVm::Toolchain(toolchain) = &mut vm.page {
        toolchain.unity_update_flow = update_flow_ready();
        toolchain.tools[0].update = available_update("1.0.0-beta.17", "1.0.0-beta.18");
    }
    vm.shell.update_available = true;
    vm
}

fn toolchain_up_to_date_release_link() -> ViewModel {
    let mut tools = tool_cards();
    tools[2].update = up_to_date_update_with_link(
        "2.106.0",
        "https://github.com/cli/cli/releases/tag/v2.106.0",
    );
    tools[2].release_url = Some("https://github.com/cli/cli/releases/tag/v2.106.0".to_string());

    base(Page::Toolchain, PageVm::Toolchain(toolchain_vm(tools)))
}

fn toolchain_auth_attention() -> ViewModel {
    let mut tools = tool_cards();

    // The Unity session the CLI reports as stale: still signed in, but the
    // saved token needs a refresh, so the card must offer `unity auth login`.
    let mut stale = signed_in_account(ToolId::Unity);
    stale.status = "stale".to_string();
    stale.tone = Tone::Warning;
    stale.detail = Some("The saved session needs a refresh.".to_string());
    tools[0].auth = tool_auth(vec![stale]);

    tools[1].auth = tool_auth(vec![ToolAuthRowVm {
        host: "youtrack.example.com".to_string(),
        login: "ada".to_string(),
        active: true,
        status: "invalid".to_string(),
        tone: Tone::Danger,
        detail: Some("The saved token was rejected. Run `youtrack auth login`.".to_string()),
    }]);

    base(Page::Toolchain, PageVm::Toolchain(toolchain_vm(tools)))
}

fn toolchain_loading() -> ViewModel {
    let mut tools = tool_cards();
    tools[0].identity = LoadState::Loading { previous: None };
    tools[0].update = ToolUpdateVm {
        state: LoadState::Loading { previous: None },
        can_review: false,
        review_label: "Checking for updates".to_string(),
    };
    tools[0].auth = ToolAuthVm {
        state: LoadState::Loading { previous: None },
    };

    tools[1].identity = LoadState::Loading {
        previous: Some(installed_identity(ToolId::YouTrack, "2026.1.1")),
    };
    tools[1].update = ToolUpdateVm {
        state: LoadState::Loading {
            previous: Some(ToolUpdateInfoVm::UpToDate {
                latest: "2026.1.1".to_string(),
                release_url: None,
            }),
        },
        can_review: true,
        review_label: "Review latest notes".to_string(),
    };
    tools[1].auth = ToolAuthVm {
        state: LoadState::Loading {
            previous: Some(ToolAuthInfoVm {
                configured: true,
                accounts: vec![signed_in_account(ToolId::YouTrack)],
            }),
        },
    };

    tools[2].update = ToolUpdateVm {
        state: LoadState::Loading {
            previous: Some(ToolUpdateInfoVm::Available {
                current: "2.106.0".to_string(),
                latest: "2.106.1".to_string(),
                release_url: None,
            }),
        },
        can_review: true,
        review_label: "Review update".to_string(),
    };
    tools[2].auth = ToolAuthVm {
        state: LoadState::Loading { previous: None },
    };

    base(Page::Toolchain, PageVm::Toolchain(toolchain_vm(tools)))
}

fn toolchain_load_error() -> ViewModel {
    let mut tools = tool_cards();
    tools[0].identity = LoadState::Failed {
        error: UiError {
            code: "UNEXPECTED_OUTPUT".to_string(),
            message: "The Unity CLI version could not be read.".to_string(),
            detail: Some("The CLI answered with output this app does not understand.".to_string()),
            action: None,
        },
        previous: None,
    };
    tools[1].identity = LoadState::Ready(ToolIdentityVm {
        version: None,
        version_error: Some(UiError {
            code: "VERSION_PROBE_FAILED".to_string(),
            message: "The YouTrack CLI is installed but did not report a version.".to_string(),
            detail: None,
            action: None,
        }),
        ..installed_identity(ToolId::YouTrack, "2026.1.1")
    });
    tools[1].update = ToolUpdateVm {
        state: LoadState::Failed {
            error: UiError {
                code: "NETWORK_UNREACHABLE".to_string(),
                message: "The update check could not reach the YouTrack release server."
                    .to_string(),
                detail: Some("Retry when the connection is back.".to_string()),
                action: None,
            },
            previous: Some(ToolUpdateInfoVm::UpToDate {
                latest: "2026.1.1".to_string(),
                release_url: None,
            }),
        },
        can_review: false,
        review_label: "Retry the update check".to_string(),
    };
    tools[2].auth = ToolAuthVm {
        state: LoadState::Failed {
            error: UiError {
                code: "AUTH_FAILED".to_string(),
                message: "The GitHub CLI sign-in state could not be read.".to_string(),
                detail: Some("No keyring is available in this session.".to_string()),
                action: None,
            },
            previous: None,
        },
    };

    base(Page::Toolchain, PageVm::Toolchain(toolchain_vm(tools)))
}

fn tool_update_modal(tool: ToolId, notes: LoadState<ToolNotesVm>) -> ToolUpdateModalVm {
    ToolUpdateModalVm {
        tool,
        name: match tool {
            ToolId::Unity => "Unity CLI",
            ToolId::YouTrack => "YouTrack CLI",
            ToolId::GitHub => "GitHub CLI",
        }
        .to_string(),
        current: "1.0.0".to_string(),
        target: "1.0.1".to_string(),
        notes,
        method: Some("unity self-update".to_string()),
        command: Some("unity self-update --yes --format ndjson".to_string()),
        command_kind: ToolCommandKindVm::Run,
        command_note: None,
        // Unity has no per-release URL: its check returns none, so its dialog
        // never offers Open release page. The non-Unity fixtures set their own.
        release_url: None,
        can_apply: true,
        blocked_reason: None,
        job_running: false,
    }
}

fn tool_update_view(modal: ToolUpdateModalVm) -> ViewModel {
    let mut vm = toolchain();
    vm.modal = Some(ModalVm::ToolUpdate(Box::new(modal)));
    vm
}

fn simple_tool_notes(version: &str, published_at: &str) -> ToolNotesVm {
    ToolNotesVm {
        releases: vec![ToolReleaseNotesVm {
            version: version.to_string(),
            published_at: Some(published_at.to_string()),
            url: None,
            sections: vec![ToolNoteSectionVm {
                title: "Fixed".to_string(),
                entries: vec!["The CLI no longer retries a failed download twice.".to_string()],
            }],
            breaking: Vec::new(),
            raw: String::new(),
            parse_empty: false,
        }],
        latest_only: false,
        breaking_count: 0,
    }
}

fn tool_update_breaking() -> ViewModel {
    let notes = ToolNotesVm {
        releases: vec![ToolReleaseNotesVm {
            version: "1.0.1".to_string(),
            published_at: Some("2026-11-20".to_string()),
            // Unity notes carry no per-release URL; the dialog is the source.
            url: None,
            sections: vec![
                ToolNoteSectionVm {
                    title: "Added".to_string(),
                    entries: vec![
                        "`unity toolchain status` reports every companion CLI.".to_string()
                    ],
                },
                ToolNoteSectionVm {
                    title: "Changed".to_string(),
                    entries: vec![
                        "`.unityrc` now defaults to strict mode.".to_string(),
                        "`unity editors install` prints the resolved architecture.".to_string(),
                    ],
                },
            ],
            breaking: vec![ToolBreakingVm {
                text: "`.unityrc` defaults to strict mode".to_string(),
                reason: "Unknown keys now fail the command instead of being ignored.".to_string(),
                section: "Changed".to_string(),
            }],
            raw: "## Added\n\n- `unity toolchain status` reports every companion CLI.".to_string(),
            parse_empty: false,
        }],
        latest_only: false,
        breaking_count: 1,
    };

    tool_update_view(tool_update_modal(ToolId::Unity, LoadState::Ready(notes)))
}

fn tool_update_copy_only() -> ViewModel {
    // The exact plan the controller builds for a pacman-owned gh: method
    // pacman, copy-only command, no plan note, and the blocked reason every
    // copy-only plan carries.
    let mut modal = tool_update_modal(
        ToolId::GitHub,
        LoadState::Ready(ToolNotesVm {
            releases: vec![ToolReleaseNotesVm {
                version: "2.106.1".to_string(),
                published_at: Some("2026-11-18".to_string()),
                url: Some("https://github.com/cli/cli/releases/tag/v2.106.1".to_string()),
                sections: vec![ToolNoteSectionVm {
                    title: "Fixed".to_string(),
                    entries: vec!["The token cache no longer fails a closed keyring.".to_string()],
                }],
                breaking: Vec::new(),
                raw: String::new(),
                parse_empty: false,
            }],
            latest_only: false,
            breaking_count: 0,
        }),
    );
    modal.current = "2.106.0".to_string();
    modal.target = "2.106.1".to_string();
    modal.method = Some("pacman".to_string());
    modal.command = Some("sudo pacman -S --needed github-cli".to_string());
    modal.command_kind = ToolCommandKindVm::Copy;
    modal.command_note = None;
    modal.release_url = Some("https://github.com/cli/cli/releases/tag/v2.106.1".to_string());
    modal.can_apply = false;
    modal.blocked_reason =
        Some("This update only runs outside the Hub; copy the command instead.".to_string());

    tool_update_view(modal)
}

fn tool_update_notes_error() -> ViewModel {
    let mut modal = tool_update_modal(
        ToolId::GitHub,
        LoadState::Failed {
            error: UiError {
                code: "NETWORK_UNREACHABLE".to_string(),
                message: "The release notes could not be fetched.".to_string(),
                detail: Some(
                    "The update stays blocked until the notes load; retry when the connection is back."
                        .to_string(),
                ),
                action: None,
            },
            previous: None,
        },
    );
    modal.current = "2.106.0".to_string();
    modal.target = "2.106.1".to_string();
    modal.release_url = Some("https://github.com/cli/cli/releases".to_string());
    modal.can_apply = false;
    modal.blocked_reason =
        Some("Release notes failed to load, so the update stays blocked.".to_string());

    tool_update_view(modal)
}

fn tool_update_raw_fallback() -> ViewModel {
    let mut modal = tool_update_modal(
        ToolId::GitHub,
        LoadState::Ready(ToolNotesVm {
            releases: vec![ToolReleaseNotesVm {
                version: "2.106.1".to_string(),
                published_at: Some("2026-11-12".to_string()),
                url: Some(
                    "https://github.com/cli/cli/releases/tag/v2.106.1".to_string(),
                ),
                sections: Vec::new(),
                breaking: Vec::new(),
                raw: "gh 2.106.1\n\nThis release fixes a panic when the token cache is unreadable.\n\nView the full changelog at https://github.com/cli/cli/releases/tag/v2.106.1"
                    .to_string(),
                parse_empty: true,
            }],
            latest_only: true,
            breaking_count: 0,
        }),
    );
    modal.current = "2.106.0".to_string();
    modal.target = "2.106.1".to_string();
    modal.method = Some("gh upgrade".to_string());
    modal.command = Some("gh upgrade".to_string());
    modal.release_url = Some("https://github.com/cli/cli/releases".to_string());

    tool_update_view(modal)
}

fn tool_update_running() -> ViewModel {
    let mut modal = tool_update_modal(
        ToolId::Unity,
        LoadState::Ready(simple_tool_notes("1.0.1", "2026-11-20")),
    );
    modal.job_running = true;
    modal.can_apply = false;
    modal.blocked_reason = Some("A job is already running.".to_string());

    tool_update_view(modal)
}

fn error_actionable() -> ViewModel {
    let mut vm = projects();
    if let PageVm::Projects(projects) = &mut vm.page {
        projects.projects = LoadState::Failed {
            error: UiError {
                code: "NETWORK_UNREACHABLE".to_string(),
                message: "A Unity service could not be reached.".to_string(),
                detail: Some(
                    "Retry when the connection is back. The CLI is using the configured proxy `UNITY_PROXY=http://proxy.example:8080`; if that proxy is down, fix it or unset it first."
                        .to_string(),
                ),
                action: Some(ErrorActionVm {
                    label: "Retry".to_string(),
                    command: None,
                    kind: ErrorActionKind::Retry("read:projects".to_string()),
                }),
            },
            previous: None,
        };
    }
    vm
}

fn error_unknown_code() -> ViewModel {
    let mut vm = projects();
    if let PageVm::Projects(projects) = &mut vm.page {
        projects.projects = LoadState::Failed {
            error: UiError {
                code: "FUTURE_CLI_CODE".to_string(),
                message: "The Unity CLI returned an error this app does not know yet.".to_string(),
                detail: Some(
                    "The CLI message and code are shown verbatim; no action is guessed."
                        .to_string(),
                ),
                action: None,
            },
            previous: None,
        };
    }
    vm
}

fn editors() -> ViewModel {
    base(
        Page::Editors,
        PageVm::Editors(EditorsVm {
            installed: LoadState::Ready(vec![
                EditorRowVm {
                    version: "6000.1.1f1".to_string(),
                    architecture: "x86_64".to_string(),
                    is_default: true,
                    modules: vec!["linux-il2cpp".to_string(), "linux-server".to_string()],
                },
                EditorRowVm {
                    version: "2022.3.62f1".to_string(),
                    architecture: "x86_64".to_string(),
                    is_default: false,
                    modules: Vec::new(),
                },
                EditorRowVm {
                    version: "6000.3.15f1".to_string(),
                    architecture: "x86_64".to_string(),
                    is_default: false,
                    modules: vec![
                        "Android Build Support".to_string(),
                        "Android SDK & NDK Tools".to_string(),
                        "Documentation".to_string(),
                    ],
                },
            ]),
            install: InstallEditorVm {
                version_input: "lts".to_string(),
                architecture: None,
                architecture_options: architecture_options(None),
                modules: LoadState::Ready(vec![
                    ModuleOptionVm {
                        id: "linux-il2cpp".to_string(),
                        label: "Linux IL2CPP Build Support  ·  1.2 GB".to_string(),
                        selected: true,
                    },
                    ModuleOptionVm {
                        id: "webgl".to_string(),
                        label: "WebGL Build Support  ·  800 MB".to_string(),
                        selected: false,
                    },
                ]),
                available_count: 2,
                headless: false,
                headless_available: true,
                accept_eula: false,
                can_install: true,
                second_build_warning: None,
                preview: None,
                preview_note: None,
                preview_error: None,
                preview_loading: false,
                advanced: advanced_fixture(),
                command_preview: "unity install lts --yes --format ndjson --no-pager --no-banner --non-interactive".to_string(),
                resume_offer: None,
                download_report: None,
            },
            releases: LoadState::Ready(vec![
                ReleaseRowVm {
                    version: "6000.3.0f1".to_string(),
                    architecture: "x86_64".to_string(),
                    stream: "LTS".to_string(),
                    stream_tone: Tone::Success,
                    installed: false,
                },
                ReleaseRowVm {
                    version: "6000.2.0b1".to_string(),
                    architecture: "x86_64".to_string(),
                    stream: "Beta".to_string(),
                    stream_tone: Tone::Warning,
                    installed: true,
                },
            ]),
            prune: LoadState::Idle,
        }),
    )
}

fn editors_loading() -> ViewModel {
    let mut vm = editors();
    if let PageVm::Editors(editors_vm) = &mut vm.page {
        editors_vm.installed = LoadState::Loading { previous: None };
        editors_vm.releases = LoadState::Loading { previous: None };
    }
    vm
}

fn editors_empty() -> ViewModel {
    let mut vm = editors();
    if let PageVm::Editors(editors_vm) = &mut vm.page {
        editors_vm.installed = LoadState::Ready(Vec::new());
        editors_vm.releases = LoadState::Ready(Vec::new());
    }
    vm
}

fn editors_error() -> ViewModel {
    let mut vm = editors();
    if let PageVm::Editors(editors_vm) = &mut vm.page {
        editors_vm.installed = LoadState::Failed {
            error: UiError {
                code: "UNEXPECTED_OUTPUT".to_string(),
                message: "Could not read installed Editors.".to_string(),
                detail: Some("The CLI returned an unexpected document.".to_string()),
                action: None,
            },
            previous: None,
        };
        editors_vm.releases = LoadState::Failed {
            error: UiError {
                code: "NETWORK_UNREACHABLE".to_string(),
                message: "Could not reach the Unity release service.".to_string(),
                detail: Some("The installed Editors list is independent of this read.".to_string()),
                action: None,
            },
            previous: None,
        };
    }
    vm
}

fn architecture_options(selected: Option<&str>) -> Vec<ArchitectureOptionVm> {
    [None, Some("x86_64"), Some("arm64")]
        .into_iter()
        .map(|architecture| ArchitectureOptionVm {
            label: architecture.unwrap_or("Host default").to_string(),
            selected: architecture == selected,
            architecture: architecture.map(str::to_string),
        })
        .collect()
}

fn editors_two_builds() -> ViewModel {
    let mut vm = editors();
    if let PageVm::Editors(editors_vm) = &mut vm.page {
        editors_vm.installed = LoadState::Ready(vec![
            EditorRowVm {
                version: "6000.1.1f1".to_string(),
                architecture: "arm64".to_string(),
                is_default: true,
                modules: vec!["mac-il2cpp".to_string()],
            },
            EditorRowVm {
                version: "6000.1.1f1".to_string(),
                architecture: "x86_64".to_string(),
                is_default: false,
                modules: vec!["linux-il2cpp".to_string(), "linux-server".to_string()],
            },
        ]);
        editors_vm.install = InstallEditorVm {
            version_input: "6000.1.1f1".to_string(),
            architecture: Some("x86_64".to_string()),
            architecture_options: architecture_options(Some("x86_64")),
            modules: LoadState::Ready(Vec::new()),
            available_count: 0,
            headless: false,
            headless_available: true,
            accept_eula: true,
            can_install: true,
            second_build_warning: Some(
                "Unity 6000.1.1f1 is already installed for arm64. Installing the x86_64 build keeps both on disk, and projects pinned to the existing build keep using it."
                    .to_string(),
            ),
            preview: Some(unity_hub_model::InstallPreviewVm {
                editor_version: "6000.1.1f1".to_string(),
                architecture: Some("x86_64".to_string()),
                download_size: "6.4 GB".to_string(),
                module_count: 0,
            }),
            preview_note: None,
            preview_error: None,
            preview_loading: false,
            advanced: advanced_fixture(),
            command_preview: "unity install 6000.1.1f1 --yes --architecture x86_64 --accept-eula --format ndjson".to_string(),
            resume_offer: None,
            download_report: None,
        };
    }
    vm
}

/// No stored default: no row shows the badge.
fn editors_default_cleared() -> ViewModel {
    let mut vm = editors();
    if let PageVm::Editors(editors_vm) = &mut vm.page {
        if let LoadState::Ready(rows) = &mut editors_vm.installed {
            for row in rows {
                row.is_default = false;
            }
        }
    }
    vm
}

fn advanced_fixture() -> InstallAdvancedVm {
    InstallAdvancedVm {
        expanded: false,
        resume: false,
        download_only: false,
        no_wait: false,
        timeout_input: String::new(),
        set_default: false,
        retries_input: String::new(),
        conflict_note: None,
        timeout_error: None,
        retries_error: None,
        can_install: true,
    }
}

fn editors_advanced() -> ViewModel {
    let mut vm = editors();
    if let PageVm::Editors(editors_vm) = &mut vm.page {
        editors_vm.install.advanced = InstallAdvancedVm {
            expanded: true,
            resume: true,
            download_only: false,
            no_wait: true,
            timeout_input: String::new(),
            set_default: false,
            retries_input: "2".to_string(),
            conflict_note: Some(
                "No-wait fails immediately when another install holds the lock, so it cleared the timeout. The CLI refuses both at once."
                    .to_string(),
            ),
            timeout_error: None,
            retries_error: None,
            can_install: true,
        };
        editors_vm.install.command_preview =
            "unity install lts --yes --resume --no-wait --format ndjson".to_string();
    }
    vm
}

fn editors_resume_offered() -> ViewModel {
    let mut vm = editors();
    if let PageVm::Editors(editors_vm) = &mut vm.page {
        editors_vm.install.resume_offer = Some(unity_hub_model::ResumeInstallVm {
            version: "6000.3.15f1".to_string(),
            architecture: "x86_64".to_string(),
            reason: "The CLI kept the partial download at /home/ada/Unity/Cache/6000.3.15f1."
                .to_string(),
            can_resume: true,
        });
    }
    vm
}

fn editors_download_only_done() -> ViewModel {
    let mut vm = editors();
    if let PageVm::Editors(editors_vm) = &mut vm.page {
        editors_vm.install.advanced = InstallAdvancedVm {
            expanded: true,
            download_only: true,
            ..advanced_fixture()
        };
        editors_vm.install.download_report = Some(
            "Files downloaded to /home/ada/Unity/downloads. Nothing was installed or registered, so no Editor was added."
                .to_string(),
        );
    }
    vm
}

fn prune_report_fixture() -> PruneReportVm {
    PruneReportVm {
        unused: vec![
            PruneCandidateVm {
                version: "6000.3.27f2".to_string(),
                architecture: "x86_64".to_string(),
                path: "/home/ada/Unity/6000.3.27f2".to_string(),
                size: Some("8.1 GB".to_string()),
                reason: "Reported unused by `unity editors prune`.".to_string(),
            },
            PruneCandidateVm {
                version: "2022.3.10f1".to_string(),
                architecture: "arm64".to_string(),
                path: "/home/ada/Unity/2022.3.10f1".to_string(),
                size: Some("5.3 GB".to_string()),
                reason: "Reported unused by `unity editors prune`.".to_string(),
            },
        ],
        missing: vec![PruneCandidateVm {
            version: "6000.0.0b1".to_string(),
            architecture: "x86_64".to_string(),
            path: "/Volumes/External/Unity/6000.0.0b1".to_string(),
            size: None,
            reason: "Reported missing by `unity editors prune --remove-missing`.".to_string(),
        }],
        reclaimable: "13.4 GB".to_string(),
        removed: false,
    }
}

fn prune_modal_baseline(report: LoadState<PruneReportVm>) -> PruneEditorsVm {
    PruneEditorsVm {
        report,
        confirmed: false,
        missing_confirmed: false,
        force: false,
        force_available: false,
        scan_command: "unity editors prune --remove-missing --format json --no-pager --no-banner --non-interactive".to_string(),
        remove_command: "unity editors prune --remove --yes --format ndjson --no-pager --no-banner --non-interactive".to_string(),
        missing_command: "unity editors prune --remove-missing --yes --format ndjson --no-pager --no-banner --non-interactive".to_string(),
        remove_label: "Remove 2 unused Editors (13.4 GB)".to_string(),
        missing_label: "Remove 1 missing registry entry (no files deleted)".to_string(),
        confirm_label: "I understand these Editors and their files will be uninstalled: Unity 6000.3.27f2 (x86_64, 8.1 GB), Unity 2022.3.10f1 (arm64, 5.3 GB).".to_string(),
        missing_confirm_label: "I understand only these registry entries are dropped; no files are deleted: Unity 6000.0.0b1 (x86_64).".to_string(),
        can_remove: false,
        can_remove_missing: false,
        error: None,
        job_running: false,
    }
}

fn prune_modal_with(
    report: LoadState<PruneReportVm>,
    configure: impl FnOnce(&mut PruneEditorsVm),
) -> ViewModel {
    let mut vm = editors();
    let mut prune = prune_modal_baseline(report);
    configure(&mut prune);
    vm.modal = Some(ModalVm::PruneEditors(prune));
    vm
}

fn prune_modal() -> ViewModel {
    prune_modal_with(LoadState::Ready(prune_report_fixture()), |_| {})
}

fn prune_modal_loading() -> ViewModel {
    prune_modal_with(LoadState::Loading { previous: None }, |_| {})
}

fn prune_modal_rescanning() -> ViewModel {
    prune_modal_with(
        LoadState::Loading {
            previous: Some(prune_report_fixture()),
        },
        |_| {},
    )
}

fn prune_modal_failed() -> ViewModel {
    prune_modal_with(
        LoadState::Failed {
            error: UiError {
                code: "NETWORK_UNREACHABLE".to_string(),
                message: "The prune report could not be read.".to_string(),
                detail: Some("Retry when the connection is back.".to_string()),
                action: None,
            },
            previous: Some(prune_report_fixture()),
        },
        |_| {},
    )
}

fn prune_modal_empty() -> ViewModel {
    prune_modal_with(
        LoadState::Ready(PruneReportVm {
            unused: Vec::new(),
            missing: Vec::new(),
            reclaimable: "0 B".to_string(),
            removed: false,
        }),
        |_| {},
    )
}

fn prune_modal_confirmed() -> ViewModel {
    prune_modal_with(LoadState::Ready(prune_report_fixture()), |prune| {
        prune.confirmed = true;
        prune.force_available = true;
        prune.can_remove = true;
    })
}

fn prune_modal_missing() -> ViewModel {
    prune_modal_with(LoadState::Ready(prune_report_fixture()), |prune| {
        prune.missing_confirmed = true;
        prune.can_remove_missing = true;
    })
}

fn prune_modal_running() -> ViewModel {
    prune_modal_with(LoadState::Ready(prune_report_fixture()), |prune| {
        prune.confirmed = true;
        prune.job_running = true;
        prune.can_remove = false;
        prune.can_remove_missing = false;
    })
}

fn prune_modal_force_offer() -> ViewModel {
    prune_modal_with(LoadState::Ready(prune_report_fixture()), |prune| {
        prune.confirmed = true;
        prune.force_available = true;
        prune.force = true;
        prune.can_remove = true;
        prune.remove_command = "unity editors prune --remove --yes --force --format ndjson --no-pager --no-banner --non-interactive".to_string();
        prune.error = Some(UiError {
            code: "EDITORS_PRUNE_EDITOR_CHECK_FAILED".to_string(),
            message: "Could not detect running Editors.".to_string(),
            detail: Some(
                "Review the running Editors, then retry with --force only if you want to remove them anyway."
                    .to_string(),
            ),
            action: None,
        });
    })
}

fn verify_modal_baseline(state: LoadState<VerifyResultVm>, show_raw: bool) -> VerifyEditorVm {
    VerifyEditorVm {
        version: "6000.6.6f1".to_string(),
        architecture: "x86_64".to_string(),
        command: "unity editors verify 6000.6.6f1 --architecture x86_64 --format json --no-pager --no-banner --non-interactive".to_string(),
        state,
        show_raw,
    }
}

fn verify_modal_with(state: LoadState<VerifyResultVm>, show_raw: bool) -> ViewModel {
    let mut vm = editors();
    vm.modal = Some(ModalVm::VerifyEditor(verify_modal_baseline(
        state, show_raw,
    )));
    vm
}

fn verify_failed_result() -> VerifyResultVm {
    VerifyResultVm {
        version: "6000.6.6f1".to_string(),
        architecture: "x86_64".to_string(),
        ok: false,
        checks: vec![
            VerifyCheckVm {
                component: "Editor".to_string(),
                kind: "Editor".to_string(),
                status: CheckStatus::Pass,
                path: Some("/home/ada/Unity/6000.6.6f1/Editor/Unity".to_string()),
                repair_command: None,
            },
            VerifyCheckVm {
                component: "Windows Mono".to_string(),
                kind: "Module".to_string(),
                status: CheckStatus::Warn,
                path: Some("/home/ada/Unity/6000.6.6f1/Editor/Data/PlaybackEngines/WindowsStandaloneSupport".to_string()),
                repair_command: None,
            },
            VerifyCheckVm {
                component: "iOS".to_string(),
                kind: "Module".to_string(),
                status: CheckStatus::Fail,
                path: Some("/home/ada/Unity/6000.6.6f1/Editor/Data/PlaybackEngines/iOSSupport".to_string()),
                repair_command: Some("unity install-modules --editor-version 6000.6.6f1 --architecture x86_64 -m ios --yes".to_string()),
            },
            VerifyCheckVm {
                component: "Linux IL2CPP".to_string(),
                kind: "Module".to_string(),
                status: CheckStatus::Unknown,
                path: None,
                repair_command: None,
            },
        ],
        failed_count: 1,
        repair_command: Some("unity install-modules --editor-version 6000.6.6f1 --architecture x86_64 -m ios --yes".to_string()),
        raw: "{\n  \"success\": false,\n  \"command\": \"editors verify\",\n  \"data\": {\n    \"version\": \"6000.6.6f1\",\n    \"architecture\": \"x86_64\",\n    \"ok\": false,\n    \"components\": [\n      { \"component\": \"iOS\", \"status\": \"missing\" }\n    ]\n  },\n  \"errors\": [\n    { \"code\": \"EDITORS_VERIFY_FAILED\", \"message\": \"1 component is missing.\" }\n  ]\n}".to_string(),
    }
}

fn verify_modal() -> ViewModel {
    verify_modal_with(LoadState::Ready(verify_failed_result()), true)
}

fn verify_modal_loading() -> ViewModel {
    verify_modal_with(LoadState::Loading { previous: None }, false)
}

fn verify_modal_all_passed() -> ViewModel {
    verify_modal_with(
        LoadState::Ready(VerifyResultVm {
            version: "6000.6.6f1".to_string(),
            architecture: "x86_64".to_string(),
            ok: true,
            checks: Vec::new(),
            failed_count: 0,
            repair_command: None,
            raw: "{\"success\":true,\"data\":{\"ok\":true,\"components\":[]}}".to_string(),
        }),
        false,
    )
}

fn verify_modal_failed_read() -> ViewModel {
    verify_modal_with(
        LoadState::Failed {
            error: UiError {
                code: "EDITOR_NOT_FOUND".to_string(),
                message: "The Editor build is no longer installed.".to_string(),
                detail: Some("Refresh the Editors list and choose an installed build.".to_string()),
                action: None,
            },
            previous: None,
        },
        false,
    )
}

fn rollback_modal() -> ViewModel {
    let mut vm = projects();
    vm.modal = Some(ModalVm::RollbackCli(RollbackCliVm {
        version_input: "1.0.0-beta.16".to_string(),
        restore_label: "Unity CLI 1.0.0-beta.16".to_string(),
        confirmed: true,
        can_rollback: true,
        command: "unity self-update --rollback 1.0.0-beta.16 --yes --format ndjson --no-pager --no-banner --non-interactive".to_string(),
        error: None,
        job_running: false,
    }));
    vm
}

fn rollback_modal_bad_args() -> ViewModel {
    let mut vm = rollback_modal();
    if let Some(ModalVm::RollbackCli(rollback)) = &mut vm.modal {
        rollback.error = Some(UiError {
            code: "BAD_ARGS".to_string(),
            message: "The CLI refused the rollback arguments.".to_string(),
            detail: Some(
                "Rollback cannot be combined with --check, --changelog, --target, --channel or --dry-run. No binary changed."
                    .to_string(),
            ),
            action: Some(ErrorActionVm {
                label: "Copy the command".to_string(),
                command: Some("unity self-update --rollback".to_string()),
                kind: ErrorActionKind::ShowCommand,
            }),
        });
    }
    vm
}

fn projects() -> ViewModel {
    base(
        Page::Projects,
        PageVm::Projects(ProjectsVm {
            search: String::new(),
            total_count: 3,
            visible_count: 3,
            projects: LoadState::Ready(vec![
                ProjectRowVm {
                    path: "/home/ada/Games/Orbital".to_string(),
                    title: "Orbital".to_string(),
                    version: "6000.1.1f1".to_string(),
                    architecture: "arm64".to_string(),
                    pipeline: Some(BadgeVm {
                        label: "URP".to_string(),
                        tone: Tone::Highlight,
                    }),
                    build_target: "Linux".to_string(),
                    short_path: "…/Games/Orbital".to_string(),
                    modified: "Oct 31, 2026".to_string(),
                    is_favorite: true,
                    missing: false,
                    badges: vec![BadgeVm {
                        label: "Unity Cloud".to_string(),
                        tone: Tone::Info,
                    }],
                },
                ProjectRowVm {
                    path: "/home/ada/Tools/LevelKit".to_string(),
                    title: "LevelKit".to_string(),
                    version: "2022.3.62f1".to_string(),
                    architecture: "x86_64".to_string(),
                    pipeline: None,
                    build_target: "—".to_string(),
                    short_path: "…/Tools/LevelKit".to_string(),
                    modified: "Sep 12, 2026".to_string(),
                    is_favorite: false,
                    missing: false,
                    badges: vec![BadgeVm {
                        label: "Editor not installed".to_string(),
                        tone: Tone::Warning,
                    }],
                },
                ProjectRowVm {
                    path: "C:\\Users\\ada\\DustGames\\GitProjects\\RoomBattleMultiplayer"
                        .to_string(),
                    title: "RoomBattleMultiplayer".to_string(),
                    version: "6000.0.61f1".to_string(),
                    architecture: "x86_64".to_string(),
                    pipeline: Some(BadgeVm {
                        label: "URP".to_string(),
                        tone: Tone::Highlight,
                    }),
                    build_target: "Windows".to_string(),
                    short_path: "…\\RoomBattleMultiplayer".to_string(),
                    modified: "Dec 4, 2026".to_string(),
                    is_favorite: false,
                    missing: false,
                    badges: vec![
                        BadgeVm {
                            label: "Unity Cloud".to_string(),
                            tone: Tone::Info,
                        },
                        BadgeVm {
                            label: "github".to_string(),
                            tone: Tone::Neutral,
                        },
                    ],
                },
            ]),
        }),
    )
}

fn projects_missing_folder() -> ViewModel {
    let mut vm = projects();
    if let PageVm::Projects(projects) = &mut vm.page {
        projects.total_count = 1;
        projects.visible_count = 1;
        projects.projects = LoadState::Ready(vec![ProjectRowVm {
            path: "/home/ada/Games/MovedGame".to_string(),
            title: "MovedGame".to_string(),
            version: "6000.1.1f1".to_string(),
            architecture: "arm64".to_string(),
            pipeline: None,
            build_target: "—".to_string(),
            short_path: "…/Games/MovedGame".to_string(),
            modified: "Nov 2, 2026".to_string(),
            is_favorite: false,
            missing: true,
            badges: vec![BadgeVm {
                label: "Folder missing".to_string(),
                tone: Tone::Danger,
            }],
        }]);
    }
    vm
}

fn projects_loading() -> ViewModel {
    let mut vm = projects();
    if let PageVm::Projects(projects) = &mut vm.page {
        projects.total_count = 0;
        projects.visible_count = 0;
        projects.projects = LoadState::Loading { previous: None };
    }
    vm
}

fn projects_empty() -> ViewModel {
    let mut vm = projects();
    if let PageVm::Projects(projects) = &mut vm.page {
        projects.total_count = 0;
        projects.visible_count = 0;
        projects.projects = LoadState::Ready(Vec::new());
    }
    vm
}

fn projects_error() -> ViewModel {
    let mut vm = projects();
    if let PageVm::Projects(projects) = &mut vm.page {
        projects.total_count = 0;
        projects.visible_count = 0;
        projects.projects = LoadState::Failed {
            error: UiError {
                code: "UNEXPECTED_OUTPUT".to_string(),
                message: "Could not read the project registry.".to_string(),
                detail: Some("The CLI returned an unexpected document.".to_string()),
                action: None,
            },
            previous: None,
        };
    }
    vm
}

fn doctor_fixture() -> DoctorVm {
    DoctorVm {
        platform: "linux".to_string(),
        arch: "x86_64".to_string(),
        runtime_version: "8.0.4".to_string(),
        node_version: "22.11.0".to_string(),
        cli_version: "1.0.0-beta.17".to_string(),
        install_path: "/home/ada/.unity".to_string(),
        log_directory: "/home/ada/.unity/logs".to_string(),
        checks: vec![
            DoctorCheckVm {
                id: "path-available".to_string(),
                label: "Path available".to_string(),
                status: CheckStatus::Pass,
                detail: Some("Directory: /home/ada/.local/bin".to_string()),
            },
            DoctorCheckVm {
                id: "git-credential-helper".to_string(),
                label: "Git credential helper".to_string(),
                status: CheckStatus::Warn,
                detail: Some("Helper: none".to_string()),
            },
            DoctorCheckVm {
                id: "disk-space".to_string(),
                label: "Disk space".to_string(),
                status: CheckStatus::Fail,
                detail: Some("Available: 2.1 GB · Required: 15 GB".to_string()),
            },
            DoctorCheckVm {
                id: "fex-emu".to_string(),
                label: "FEX emu".to_string(),
                status: CheckStatus::Info,
                detail: Some("Detected: false".to_string()),
            },
            DoctorCheckVm {
                id: "future-check".to_string(),
                label: "Future check".to_string(),
                status: CheckStatus::Unknown,
                detail: None,
            },
        ],
        auth: Some("Logged in: true · User: ada@example.com".to_string()),
        license: Some("Active: true · Product: Unity Pro".to_string()),
        raw: "{\n  \"platform\": \"linux\",\n  \"arch\": \"x86_64\",\n  \"runtimeVersion\": \"8.0.4\",\n  \"cliVersion\": \"1.0.0-beta.17\",\n  \"checks\": [\n    { \"id\": \"path-available\", \"status\": \"pass\" },\n    { \"id\": \"git-credential-helper\", \"status\": \"warn\" },\n    { \"id\": \"disk-space\", \"status\": \"fail\" }\n  ]\n}"
            .to_string(),
    }
}

fn environment_fixture() -> EnvironmentVm {
    EnvironmentVm {
        user_data_path: "/home/ada/.config/Unity".to_string(),
        editor_install_path: "/home/ada/Unity/Editors".to_string(),
        download_cache_path: "/home/ada/Unity/Cache".to_string(),
        config_path: "/home/ada/.unity".to_string(),
        cli_version: "1.0.0-beta.17".to_string(),
        hub_version: "0.2.1".to_string(),
        proxy: Some(ProxyVm {
            url: "http://proxy.example:8080".to_string(),
            source: "env".to_string(),
            auth_source: "keyring".to_string(),
            no_proxy: vec!["localhost".to_string(), "127.0.0.1".to_string()],
        }),
    }
}

fn diagnose_fixture(topic: DiagnoseTopic) -> DiagnoseReportVm {
    let text = match topic {
        DiagnoseTopic::Proxy => {
            "Proxy diagnostic (redacted)\n\nResolved proxy: http://proxy.example:8080\nSource: env\nAuth source: keyring\nNo proxy: localhost, 127.0.0.1\n\nCA bundle: system\nPAC: not configured\nCredentials: present in the OS credential store\n\nA copy was written to /home/ada/.unity/logs/proxy-report.txt"
        }
        DiagnoseTopic::Accelerator => {
            "Unity Accelerator diagnostic\n\nResolved endpoint: 127.0.0.1:10080\nSource: settings\nDisabled: no\n\nProject cache server: disabled\nReachability: connection refused (ECONNREFUSED, 5.0 s)\n"
        }
        DiagnoseTopic::Update => {
            "Unity CLI update diagnostic\n\nChannel: beta\nManifest: https://services.api.unity.com/unity/cli/manifest.json\nCurrent: 1.0.0-beta.17\nLatest: 1.0.0-beta.17\nHolding update back: none\n"
        }
    };

    DiagnoseReportVm {
        topic,
        text: text.to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
fn skill_row_fixture(
    name: &str,
    scope: &str,
    version: &str,
    pinned: bool,
    path: &str,
    source_url: &str,
    repository: Option<&str>,
    agents: &[&str],
    warning: Option<&str>,
) -> SkillRowVm {
    let scope_kind = if scope == "project" {
        SkillScopeVm::Project
    } else {
        SkillScopeVm::User
    };
    let cross_agent = path.contains("/.agents/skills/");
    let migration_hint = (!cross_agent).then(|| match scope_kind {
        SkillScopeVm::User => {
            "Agent-specific location. Recommended: migrate to `~/.agents/skills` so every compatible agent can use it."
                .to_string()
        }
        SkillScopeVm::Project => {
            "Agent-specific location. Recommended: migrate to `.agents/skills` in this project so every compatible agent can use it."
                .to_string()
        }
    });
    SkillRowVm {
        name: name.to_string(),
        scope: scope.to_string(),
        scope_kind,
        version: version.to_string(),
        pinned,
        path: path.to_string(),
        source_url: source_url.to_string(),
        repository: repository.map(str::to_string),
        github_backed: repository.is_some(),
        agent_hosts: agents.iter().map(|agent| (*agent).to_string()).collect(),
        cross_agent,
        migration_hint,
        warning: warning.map(str::to_string),
    }
}

fn skills_install_form() -> SkillInstallFormVm {
    SkillInstallFormVm {
        repository: "cli/cli".to_string(),
        repository_error: None,
        skill: "gh".to_string(),
        skill_error: None,
        version: String::new(),
        version_error: None,
        agent: "universal".to_string(),
        agent_options: skills_agent_options(),
        agent_error: None,
        scope: SkillScopeVm::Project,
        project_scope_available: true,
        project_scope_path: Some("/home/ada/Games/Orbital".to_string()),
        project_scope_note: None,
        all: false,
        force: false,
        command: "gh skill install cli/cli gh --scope project --agent universal".to_string(),
        can_install: true,
    }
}

fn skills_agent_options() -> Vec<String> {
    vec![
        "universal".to_string(),
        "github-copilot".to_string(),
        "claude-code".to_string(),
        "cursor".to_string(),
        "codex".to_string(),
        "antigravity2.0".to_string(),
        "opencode".to_string(),
    ]
}

fn skill_migration_fixture(github_backed: bool) -> ViewModel {
    let mut vm = skills();
    let command = if github_backed {
        "gh skill install cli/cli gh@v2.106.1 --agent universal --scope user".to_string()
    } else {
        "gh skill install /home/ada/.config/opencode/skills/ask-matt ask-matt --from-local --agent universal --scope user"
            .to_string()
    };
    vm.modal = Some(ModalVm::SkillMigration(Box::new(SkillMigrationVm {
        source_name: if github_backed { "gh" } else { "ask-matt" }.to_string(),
        source_path: if github_backed {
            "/home/ada/.config/opencode/skills/gh".to_string()
        } else {
            "/home/ada/.config/opencode/skills/ask-matt".to_string()
        },
        source_scope: SkillScopeVm::User,
        source_agents: vec!["opencode".to_string()],
        github_backed,
        repository: github_backed.then(|| "cli/cli".to_string()),
        version: if github_backed {
            "v2.106.1".to_string()
        } else {
            String::new()
        },
        pinned: false,
        agent: "universal".to_string(),
        agent_options: skills_agent_options(),
        scope: SkillScopeVm::User,
        project_scope_available: true,
        project_scope_path: Some("/home/ada/Games/Orbital".to_string()),
        project_scope_note: None,
        force: false,
        command,
        can_apply: true,
        job_running: false,
        error: None,
    })));
    vm
}

fn skills_migration_modal() -> ViewModel {
    skill_migration_fixture(true)
}

fn skills_migration_modal_local() -> ViewModel {
    skill_migration_fixture(false)
}

fn skills_migration_modal_running() -> ViewModel {
    let mut vm = skill_migration_fixture(true);
    if let Some(ModalVm::SkillMigration(migration)) = &mut vm.modal {
        migration.job_running = true;
        migration.can_apply = false;
    }
    vm
}

fn skills_confirm_removal_modal() -> ViewModel {
    let mut vm = skills();
    vm.modal = Some(ModalVm::ConfirmSkillRemoval(Box::new(
        ConfirmSkillRemovalVm {
            skill_name: "ask-matt".to_string(),
            source_path: "/home/ada/.config/opencode/skills/ask-matt".to_string(),
            target_agent: "universal".to_string(),
            target_scope: SkillScopeVm::User,
            can_remove: true,
            job_running: false,
            error: None,
        },
    )));
    vm
}

fn skills_user_catalog() -> Vec<SkillRowVm> {
    vec![
        skill_row_fixture(
            "gh",
            "user",
            "v2.106.1",
            false,
            "/home/ada/.agents/skills/gh",
            "https://github.com/cli/cli",
            Some("cli/cli"),
            &["codex", "opencode"],
            None,
        ),
        skill_row_fixture(
            "find-skills",
            "user",
            "v1.10.1",
            false,
            "/home/ada/.agents/skills/find-skills",
            "https://github.com/vercel-labs/skills",
            Some("vercel-labs/skills"),
            &["codex", "warp"],
            None,
        ),
        skill_row_fixture(
            "local-board",
            "user",
            "",
            false,
            "/home/ada/.config/opencode/skills/local-board",
            "",
            None,
            &["opencode"],
            Some(
                "Not installed from a GitHub repository: `gh skill update` cannot update it and the export leaves it out.",
            ),
        ),
    ]
}

fn skills_project_catalog() -> Vec<SkillRowVm> {
    vec![
        skill_row_fixture(
            "project-review",
            "project",
            "v1.2.0",
            false,
            "/home/ada/Games/Orbital/.agents/skills/project-review",
            "https://github.com/cli/cli",
            Some("cli/cli"),
            &["universal"],
            None,
        ),
        skill_row_fixture(
            "orbital-style",
            "project",
            "v0.4.0",
            false,
            "/home/ada/Games/Orbital/.opencode/skills/orbital-style",
            "https://github.com/owner/unity-skills",
            Some("owner/unity-skills"),
            &["opencode"],
            None,
        ),
    ]
}

fn skills_user_export() -> SkillExportVm {
    SkillExportVm {
        command: "gh skill install vercel-labs/skills find-skills@v1.10.1 --scope user --agent codex\ngh skill install cli/cli gh@v2.106.1 --scope user --agent codex".to_string(),
        included: 2,
        skipped: vec!["local-board".to_string()],
        warnings: Vec::new(),
    }
}

fn skills_project_export() -> SkillExportVm {
    SkillExportVm {
        command: "gh skill install cli/cli project-review@v1.2.0 --scope project --agent universal\ngh skill install owner/unity-skills orbital-style@v0.4.0 --scope project --agent opencode".to_string(),
        included: 2,
        skipped: Vec::new(),
        warnings: Vec::new(),
    }
}

fn skills_project_options() -> Vec<SkillProjectOptionVm> {
    vec![
        SkillProjectOptionVm {
            path: "/home/ada/Games/Orbital".to_string(),
            label: "Orbital — /home/ada/Games/Orbital".to_string(),
            git_root: Some("/home/ada/Games/Orbital".to_string()),
            registered: true,
        },
        SkillProjectOptionVm {
            path: "/home/ada/Games/Portfolio".to_string(),
            label: "Portfolio — /home/ada/Games/Portfolio".to_string(),
            git_root: Some("/home/ada/Games/Portfolio".to_string()),
            registered: true,
        },
    ]
}

fn skills_project() -> SkillProjectVm {
    SkillProjectVm {
        options: skills_project_options(),
        selected_path: Some("/home/ada/Games/Orbital".to_string()),
        selected_label: Some("Orbital — /home/ada/Games/Orbital".to_string()),
        git_root: Some("/home/ada/Games/Orbital".to_string()),
        note: None,
    }
}

fn skills_vm(
    user_skills: LoadState<Vec<SkillRowVm>>,
    project_skills: LoadState<Vec<SkillRowVm>>,
    user_export: SkillExportVm,
    project_export: SkillExportVm,
) -> SkillsVm {
    SkillsVm {
        user_skills,
        project_skills,
        project: skills_project(),
        install: skills_install_form(),
        update_command: "gh skill update --all".to_string(),
        update_dry_run_command: "gh skill update --all --dry-run".to_string(),
        update_cwd_note: Some("Runs in selected project root /home/ada/Games/Orbital".to_string()),
        job_running: false,
        user_export,
        project_export,
    }
}

fn skills() -> ViewModel {
    base(
        Page::Skills,
        PageVm::Skills(skills_vm(
            LoadState::Ready(skills_user_catalog()),
            LoadState::Ready(skills_project_catalog()),
            skills_user_export(),
            skills_project_export(),
        )),
    )
}

fn skills_empty() -> ViewModel {
    let mut vm = skills();
    if let PageVm::Skills(skills) = &mut vm.page {
        skills.user_skills = LoadState::Ready(Vec::new());
        skills.project_skills = LoadState::Ready(Vec::new());
        skills.user_export = SkillExportVm::default();
        skills.project_export = SkillExportVm::default();
    }
    vm
}

fn skills_installed() -> ViewModel {
    let mut vm = skills();
    if let PageVm::Skills(skills) = &mut vm.page {
        skills.user_skills = LoadState::Ready(vec![
            skill_row_fixture(
                "gh",
                "user",
                "v2.106.1",
                false,
                "/home/ada/.agents/skills/gh",
                "https://github.com/cli/cli",
                Some("cli/cli"),
                &["codex", "opencode"],
                None,
            ),
            skill_row_fixture(
                "find-skills",
                "user",
                "v1.10.1",
                false,
                "/home/ada/.agents/skills/find-skills",
                "https://github.com/vercel-labs/skills",
                Some("vercel-labs/skills"),
                &["codex", "warp"],
                None,
            ),
        ]);
        skills.user_export = SkillExportVm {
            command: "gh skill install vercel-labs/skills find-skills@v1.10.1 --scope user --agent codex\ngh skill install cli/cli gh@v2.106.1 --scope user --agent codex".to_string(),
            included: 2,
            skipped: Vec::new(),
            warnings: Vec::new(),
        };
    }
    vm
}

fn skills_project_unavailable() -> ViewModel {
    let mut vm = skills();
    if let PageVm::Skills(skills) = &mut vm.page {
        skills.install.scope = SkillScopeVm::User;
        skills.install.project_scope_available = false;
        skills.install.project_scope_path = None;
        skills.install.project_scope_note = Some(
            "Select a project in a Git repository to install project-scope skills.".to_string(),
        );
        skills.install.command =
            "gh skill install cli/cli gh --scope user --agent universal".to_string();
        skills.project.selected_path = Some("/home/ada/Downloads/Scratch".to_string());
        skills.project.selected_label =
            Some("Selected folder — /home/ada/Downloads/Scratch".to_string());
        skills.project.git_root = None;
        skills.project.note = Some(
            "The selected folder is not inside a Git repository; project-scope skills require a Git repository."
                .to_string(),
        );
        skills.project_skills = LoadState::Ready(Vec::new());
        skills.project_export = SkillExportVm::default();
        skills.update_cwd_note = Some("Runs in /home/ada (user skills only)".to_string());
    }
    vm
}

fn skills_no_project() -> ViewModel {
    let mut vm = skills();
    if let PageVm::Skills(skills) = &mut vm.page {
        skills.project.selected_path = None;
        skills.project.selected_label = None;
        skills.project.git_root = None;
        skills.project.note =
            Some("Choose a project or folder to inspect project-scope skills.".to_string());
        skills.project_skills = LoadState::Idle;
        skills.project_export = SkillExportVm::default();
    }
    vm
}

fn skills_project_not_git() -> ViewModel {
    let mut vm = skills();
    if let PageVm::Skills(skills) = &mut vm.page {
        skills.project.options.insert(
            0,
            SkillProjectOptionVm {
                path: "/home/ada/Downloads/Scratch".to_string(),
                label: "Selected folder — /home/ada/Downloads/Scratch".to_string(),
                git_root: None,
                registered: false,
            },
        );
        skills.project.selected_path = Some("/home/ada/Downloads/Scratch".to_string());
        skills.project.selected_label =
            Some("Selected folder — /home/ada/Downloads/Scratch".to_string());
        skills.project.git_root = None;
        skills.project.note = Some(
            "The selected folder is not inside a Git repository; project-scope skills require a Git repository."
                .to_string(),
        );
        skills.project_skills = LoadState::Ready(Vec::new());
        skills.project_export = SkillExportVm::default();
    }
    vm
}

fn skills_job_running() -> ViewModel {
    let mut vm = skills();
    if let PageVm::Skills(skills) = &mut vm.page {
        skills.job_running = true;
        skills.install.can_install = false;
    }
    vm
}

fn skills_loading() -> ViewModel {
    let mut vm = skills();
    if let PageVm::Skills(skills) = &mut vm.page {
        skills.user_skills = LoadState::Loading { previous: None };
        skills.project_skills = LoadState::Loading { previous: None };
        skills.user_export = SkillExportVm::default();
        skills.project_export = SkillExportVm::default();
    }
    vm
}

fn skills_error() -> ViewModel {
    let mut vm = skills();
    if let PageVm::Skills(skills) = &mut vm.page {
        skills.user_skills = LoadState::Failed {
            error: UiError {
                code: "UNEXPECTED_OUTPUT".to_string(),
                message: "The GitHub CLI skill list returned JSON the app could not read."
                    .to_string(),
                detail: Some("`gh skill list --json` returned an unknown shape.".to_string()),
                action: Some(ErrorActionVm {
                    label: "Retry".to_string(),
                    command: None,
                    kind: ErrorActionKind::Retry("read:skill-user-list".to_string()),
                }),
            },
            previous: None,
        };
        skills.user_export = SkillExportVm::default();
    }
    vm
}

fn diagnostics() -> ViewModel {
    base(
        Page::Diagnostics,
        PageVm::Diagnostics(DiagnosticsVm {
            doctor: LoadState::Ready(doctor_fixture()),
            environment: LoadState::Ready(environment_fixture()),
            proxy_report: LoadState::Ready(diagnose_fixture(DiagnoseTopic::Proxy)),
            accelerator_report: LoadState::Ready(diagnose_fixture(DiagnoseTopic::Accelerator)),
            update_report: LoadState::Ready(diagnose_fixture(DiagnoseTopic::Update)),
            can_copy: true,
        }),
    )
}

fn diagnostics_idle() -> ViewModel {
    base(
        Page::Diagnostics,
        PageVm::Diagnostics(DiagnosticsVm {
            doctor: LoadState::Idle,
            environment: LoadState::Idle,
            proxy_report: LoadState::Idle,
            accelerator_report: LoadState::Idle,
            update_report: LoadState::Idle,
            can_copy: false,
        }),
    )
}

/// The page's normal state: the automatic reads have loaded, while
/// `unity doctor` waits for an explicit Run because its probe can prompt.
fn diagnostics_doctor_not_run() -> ViewModel {
    base(
        Page::Diagnostics,
        PageVm::Diagnostics(DiagnosticsVm {
            doctor: LoadState::Idle,
            environment: LoadState::Ready(environment_fixture()),
            proxy_report: LoadState::Ready(diagnose_fixture(DiagnoseTopic::Proxy)),
            accelerator_report: LoadState::Ready(diagnose_fixture(DiagnoseTopic::Accelerator)),
            update_report: LoadState::Ready(diagnose_fixture(DiagnoseTopic::Update)),
            can_copy: true,
        }),
    )
}

fn diagnostics_loading() -> ViewModel {
    base(
        Page::Diagnostics,
        PageVm::Diagnostics(DiagnosticsVm {
            doctor: LoadState::Loading {
                previous: Some(doctor_fixture()),
            },
            environment: LoadState::Loading { previous: None },
            proxy_report: LoadState::Loading { previous: None },
            accelerator_report: LoadState::Loading { previous: None },
            update_report: LoadState::Loading { previous: None },
            can_copy: true,
        }),
    )
}

fn diagnostics_partial_failure() -> ViewModel {
    base(
        Page::Diagnostics,
        PageVm::Diagnostics(DiagnosticsVm {
            doctor: LoadState::Ready(doctor_fixture()),
            environment: LoadState::Failed {
                error: UiError {
                    code: "NETWORK_UNREACHABLE".to_string(),
                    message: "A Unity service could not be reached.".to_string(),
                    detail: Some(
                        "The CLI is using the configured proxy `UNITY_PROXY=http://proxy.example:8080`."
                            .to_string(),
                    ),
                    action: Some(ErrorActionVm {
                        label: "Retry".to_string(),
                        command: None,
                        kind: ErrorActionKind::Retry("read:environment".to_string()),
                    }),
                },
                previous: Some(environment_fixture()),
            },
            proxy_report: LoadState::Ready(diagnose_fixture(DiagnoseTopic::Proxy)),
            accelerator_report: LoadState::Failed {
                error: UiError {
                    code: "TIMEOUT".to_string(),
                    message: "The Accelerator report timed out.".to_string(),
                    detail: None,
                    action: Some(ErrorActionVm {
                        label: "Retry".to_string(),
                        command: None,
                        kind: ErrorActionKind::Retry("read:diagnose-accelerator".to_string()),
                    }),
                },
                previous: None,
            },
            update_report: LoadState::Ready(diagnose_fixture(DiagnoseTopic::Update)),
            can_copy: true,
        }),
    )
}

fn failed_state<T>(kind: &str) -> LoadState<T> {
    LoadState::Failed {
        error: UiError {
            code: "NETWORK_UNREACHABLE".to_string(),
            message: "A Unity service could not be reached.".to_string(),
            detail: Some(
                "Retry when the connection is back. The CLI is using the configured proxy."
                    .to_string(),
            ),
            action: Some(ErrorActionVm {
                label: "Retry".to_string(),
                command: None,
                kind: ErrorActionKind::Retry(kind.to_string()),
            }),
        },
        previous: None,
    }
}

fn diagnostics_failed() -> ViewModel {
    base(
        Page::Diagnostics,
        PageVm::Diagnostics(DiagnosticsVm {
            doctor: failed_state("read:doctor"),
            environment: failed_state("read:environment"),
            proxy_report: failed_state("read:diagnose-proxy"),
            accelerator_report: failed_state("read:diagnose-accelerator"),
            update_report: failed_state("read:diagnose-update"),
            can_copy: false,
        }),
    )
}

fn changelog() -> ViewModel {
    base(
        Page::Changelog,
        PageVm::Changelog(ChangelogVm {
            loaded: true,
            versions: vec!["1.0.0-beta.16".to_string(), "1.0.0-beta.17".to_string()],
            selected_target: Some("1.0.0-beta.17".to_string()),
            show_raw: false,
            app_impact_only: false,
            docs_scope: DocsScopeVm::Automatic,
            docs_package: String::new(),
            docs_scope_note: None,
            state: LoadState::Ready(changelog_data()),
            raw: LoadState::Idle,
        }),
    )
}

fn changelog_data() -> ChangelogDataVm {
    ChangelogDataVm {
        version: "1.0.0-beta.17".to_string(),
        source: "unity-changelog".to_string(),
        source_detail: "Unity CLI 1.0.0-beta.17 release notes".to_string(),
        entry_count: 5,
        app_impact_count: 3,
        breaking_changes: vec![BreakingChangeVm {
            text: "The list subcommands were removed.".to_string(),
            section: "Removed".to_string(),
            reason: "removed".to_string(),
        }],
        sections: vec![
            ChangelogSectionVm {
                title: "Added".to_string(),
                kind: SectionKind::Added,
                entries: vec![
                    changelog_entry(
                        "`unity install-modules --architecture` now selects the build the row names.",
                        true,
                        EntryDocsVm::Idle {
                            topic: "install-modules".to_string(),
                            scope: DocsScopeVm::Cli,
                        },
                    ),
                    changelog_entry(
                        "NDJSON progress includes module download totals.",
                        false,
                        EntryDocsVm::Unavailable,
                    ),
                    changelog_entry(
                        "`unity docs Start` opens the common class page for a bare name.",
                        true,
                        EntryDocsVm::Ready {
                            topic: "MonoBehaviour.Start".to_string(),
                            url: "https://docs.unity3d.com/6000.3/Documentation/ScriptReference/MonoBehaviour.Start.html".to_string(),
                            markdown_url: Some("https://docs.unity3d.com/6000.3/Documentation/ScriptReference/MonoBehaviour.Start.md".to_string()),
                            search: false,
                        },
                    ),
                ],
            },
            ChangelogSectionVm {
                title: "Changed".to_string(),
                kind: SectionKind::Changed,
                entries: vec![
                    changelog_entry(
                        "`--non-interactive` is now the default for machine output.",
                        true,
                        EntryDocsVm::Unavailable,
                    ),
                    changelog_entry(
                        "`MonoBehaviour.Start` is documented with a clearer example.",
                        false,
                        EntryDocsVm::Idle {
                            topic: "MonoBehaviour.Start".to_string(),
                            scope: DocsScopeVm::ScriptReference,
                        },
                    ),
                ],
            },
        ],
    }
}

fn changelog_entry(text: &str, app_impact: bool, docs: EntryDocsVm) -> ChangelogEntryVm {
    ChangelogEntryVm {
        text: text.to_string(),
        app_impact,
        docs,
    }
}

fn changelog_not_loaded() -> ViewModel {
    let mut vm = changelog();
    if let PageVm::Changelog(changelog) = &mut vm.page {
        changelog.loaded = false;
        changelog.versions = Vec::new();
        changelog.selected_target = None;
        changelog.state = LoadState::Idle;
        changelog.raw = LoadState::Idle;
    }
    vm
}

fn changelog_loading() -> ViewModel {
    let mut vm = changelog();
    if let PageVm::Changelog(changelog) = &mut vm.page {
        changelog.state = LoadState::Loading { previous: None };
    }
    vm
}

fn changelog_empty() -> ViewModel {
    let mut vm = changelog();
    if let PageVm::Changelog(changelog) = &mut vm.page {
        let mut data = changelog_data();
        data.entry_count = 0;
        data.app_impact_count = 0;
        data.breaking_changes.clear();
        data.sections.clear();
        changelog.state = LoadState::Ready(data);
    }
    vm
}

fn changelog_error() -> ViewModel {
    let mut vm = changelog();
    if let PageVm::Changelog(changelog) = &mut vm.page {
        changelog.state = LoadState::Failed {
            error: UiError {
                code: "NETWORK_UNREACHABLE".to_string(),
                message: "Could not read the CLI changelog.".to_string(),
                detail: Some("The release notes service could not be reached.".to_string()),
                action: None,
            },
            previous: None,
        };
    }
    vm
}

fn changelog_filtered() -> ViewModel {
    let mut vm = changelog();
    if let PageVm::Changelog(changelog) = &mut vm.page {
        changelog.app_impact_only = true;
    }
    vm
}

fn changelog_docs_action() -> ViewModel {
    let mut vm = changelog();
    if let PageVm::Changelog(changelog) = &mut vm.page {
        if let LoadState::Ready(data) = &mut changelog.state {
            data.sections[0].entries[0].docs = EntryDocsVm::Idle {
                topic: "install-modules".to_string(),
                scope: DocsScopeVm::Cli,
            };
            data.sections[0].entries[2].docs = EntryDocsVm::Ready {
                topic: "MonoBehaviour.Start".to_string(),
                url: "https://docs.unity3d.com/6000.3/Documentation/ScriptReference/MonoBehaviour.Start.html"
                    .to_string(),
                markdown_url: Some(
                    "https://docs.unity3d.com/6000.3/Documentation/ScriptReference/MonoBehaviour.Start.md"
                        .to_string(),
                ),
                search: true,
            };
        }
    }
    vm
}

fn changelog_docs_failure() -> ViewModel {
    let mut vm = changelog();
    if let PageVm::Changelog(changelog) = &mut vm.page {
        if let LoadState::Ready(data) = &mut changelog.state {
            data.sections[0].entries[0].docs = EntryDocsVm::Failed {
                topic: "install-modules".to_string(),
                message: "The Unity CLI could not reach the documentation index.".to_string(),
            };
            data.sections[0].entries[2].docs = EntryDocsVm::Missing {
                topic: "MonoBehaviour.Start".to_string(),
            };
        }
    }
    vm
}

fn settings() -> ViewModel {
    base(
        Page::Settings,
        PageVm::Settings(SettingsVm {
            resolved_executable: "/home/ada/.local/bin/unity".to_string(),
            resolved_via: "PATH".to_string(),
            cli_path_input: String::new(),
            config_dir: "/home/ada/.config/unity-rust-hub".to_string(),
            settings_file: "/home/ada/.config/unity-rust-hub/settings.json".to_string(),
            text_scale_options: vec![
                TextScaleOptionVm {
                    percent: 100,
                    label: "100%".to_string(),
                },
                TextScaleOptionVm {
                    percent: 110,
                    label: "110%".to_string(),
                },
                TextScaleOptionVm {
                    percent: 125,
                    label: "125%".to_string(),
                },
                TextScaleOptionVm {
                    percent: 150,
                    label: "150%".to_string(),
                },
            ],
            text_scale_percent: 100,
            font_options: vec![
                "Consolas".to_string(),
                "Inter".to_string(),
                "Segoe UI".to_string(),
            ]
            .into(),
            font_family: "Inter".to_string(),
            engine_info: "1.0.0 · stable · linux/x86_64".to_string(),
        }),
    )
}

fn install_cli_modal() -> ViewModel {
    let mut vm = projects();
    vm.modal = Some(ModalVm::InstallCli(InstallCliVm {
        channels: vec![
            "stable".to_string(),
            "beta".to_string(),
            "alpha".to_string(),
        ],
        selected_channel: "stable".to_string(),
        consent: false,
        command_preview: "curl -fsSL https://unity.com/install.sh | bash".to_string(),
        can_install: false,
    }));
    vm
}

fn editor_modules_modal() -> ViewModel {
    let mut vm = editors();
    vm.modal = Some(ModalVm::EditorModules(EditorModulesVm {
        editor_version: "6000.1.1f1".to_string(),
        architecture: "x86_64".to_string(),
        installed_modules: vec!["linux-il2cpp".to_string(), "linux-server".to_string()],
        modules: LoadState::Ready(vec![
            ModuleOptionVm {
                id: "webgl".to_string(),
                label: "WebGL Build Support  ·  800 MB".to_string(),
                selected: true,
            },
            ModuleOptionVm {
                id: "android".to_string(),
                label: "Android Build Support  ·  1.4 GB".to_string(),
                selected: false,
            },
        ]),
        selected_count: 1,
        accept_eula: true,
        can_install: true,
        retries_input: "2".to_string(),
        download_directory: String::new(),
        retries_error: None,
        command_preview: "unity install-modules --editor-version 6000.1.1f1 --yes --architecture x86_64 -m webgl --accept-eula --retries 2 --format ndjson".to_string(),
    }));
    vm
}

fn upgrade_modal() -> ViewModel {
    let mut vm = projects();
    vm.modal = Some(ModalVm::UpgradeProject(UpgradeProjectVm {
        project_title: "Orbital".to_string(),
        project_path_short: "…/Games/Orbital".to_string(),
        current_version: "6000.1.1f1".to_string(),
        current_architecture: "arm64".to_string(),
        target_options: vec!["6000.3.0f1".to_string()],
        target_note: None,
        selected_target: Some("6000.3.0f1".to_string()),
        confirmed: false,
        can_upgrade: false,
        cloud_choice_required: false,
        cloud_choice: UpgradeCloudChoice::NoCloud,
        cloud_project: String::new(),
        upgrade_job_running: false,
        error: None,
    }));
    vm
}

fn upgrade_modal_cloud_choice() -> ViewModel {
    let mut vm = upgrade_modal();
    if let Some(ModalVm::UpgradeProject(upgrade)) = &mut vm.modal {
        upgrade.target_options = vec!["7000.0.0f1".to_string()];
        upgrade.selected_target = Some("7000.0.0f1".to_string());
        upgrade.cloud_choice_required = true;
        upgrade.cloud_choice = UpgradeCloudChoice::ExistingCloud;
        upgrade.cloud_project = "My Team Project".to_string();
        upgrade.confirmed = true;
        upgrade.can_upgrade = true;
        upgrade.error = Some(UiError {
            code: "CLOUD_CHOICE_REQUIRED".to_string(),
            message: "Cloud Choice Required, turns on diagnostics automatically and this project is not part of unity cloud.".to_string(),
            detail: Some(
                "Choose No Cloud, create a Cloud project, or link an existing one, then try again."
                    .to_string(),
            ),
            action: Some(ErrorActionVm {
                label: "Show the command".to_string(),
                command: Some(
                    "unity projects upgrade /games/orbital --to 7000.0.0f1 --yes --cloud-project 'My Team Project'".to_string(),
                ),
                kind: ErrorActionKind::ShowCommand,
            }),
        });
    }
    vm
}

fn remove_modal() -> ViewModel {
    let mut vm = projects();
    vm.modal = Some(ModalVm::RemoveProject(RemoveProjectVm {
        project_title: "Orbital".to_string(),
        project_path_short: "…/Games/Orbital".to_string(),
    }));
    vm
}

fn upgrade_modal_two_builds() -> ViewModel {
    let mut vm = upgrade_modal();
    if let Some(ModalVm::UpgradeProject(upgrade)) = &mut vm.modal {
        upgrade.target_note = Some(
            "6000.3.0f1 has arm64 and x86_64 builds installed. `unity projects upgrade` selects by version, not by build, so the CLI chooses which installed build opens the project; this dialog does not silently pick one. Review the builds on the Editors page before upgrading."
                .to_string(),
        );
    }
    vm
}

fn job_running() -> ViewModel {
    let mut vm = projects();
    vm.shell.job = Some(JobVm {
        id: "job-editor-install".to_string(),
        kind: "editor-install".to_string(),
        command: "unity install lts --yes --format ndjson".to_string(),
        phase: JobPhase::Running,
        progress: 42.0,
        message: Some("Downloading modules…".to_string()),
        error: None,
        logs: "downloaded 4.2 GB of 9.8 GB\n".into(),
    });
    vm
}

fn job_running_long_log() -> ViewModel {
    let mut vm = job_running();
    if let Some(job) = &mut vm.shell.job {
        job.logs = (1..=24)
            .map(|line| format!("[{line:02}] module {line} downloaded 384 MB of 512 MB\n"))
            .collect::<String>()
            .into();
    }
    vm
}

fn advisory_update() -> ViewModel {
    let mut vm = projects();
    vm.shell.notifications = vec![NotificationVm {
        id: 1,
        tone: Tone::Accent,
        label: "CLI_UPDATE_AVAILABLE".to_string(),
        message: "A new Unity CLI is available.".to_string(),
        command: Some("unity self-update".to_string()),
        can_run: false,
        state: NotificationActionState::Idle,
    }];
    vm.shell.unread = 1;
    vm
}

fn advisory_plugin_beta() -> ViewModel {
    let mut vm = editors();
    vm.shell.notifications = vec![NotificationVm {
        id: 1,
        tone: Tone::Warning,
        label: "Warning".to_string(),
        message: "This plugin is a beta release. Beta plugins can break projects.".to_string(),
        command: None,
        can_run: false,
        state: NotificationActionState::Idle,
    }];
    vm.shell.unread = 1;
    vm
}

fn advisory_unknown() -> ViewModel {
    let mut vm = projects();
    vm.shell.notifications = vec![NotificationVm {
        id: 1,
        tone: Tone::Info,
        label: "FUTURE_CODE".to_string(),
        message: "Something new happened. This CLI is newer than the app.".to_string(),
        command: None,
        can_run: false,
        state: NotificationActionState::Idle,
    }];
    vm.shell.unread = 1;
    vm
}

fn advisory_dismissed() -> ViewModel {
    let mut vm = projects();
    // A dismissal lands as a notice, which borrows the toast slot with id 0.
    vm.shell.toast = Some(ToastVm {
        id: 0,
        tone: Tone::Info,
        message: "Advisory dismissed for this CLI version.".to_string(),
    });
    vm
}

fn job_failed() -> ViewModel {
    let mut vm = projects();
    vm.shell.job = Some(JobVm {
        id: "job-project-upgrade".to_string(),
        kind: "project-upgrade".to_string(),
        command: "unity projects upgrade /games/orbital --to 6000.3.0f1 --yes".to_string(),
        phase: JobPhase::Failed,
        progress: 0.0,
        message: Some("Upgrading project…".to_string()),
        error: Some(UiError {
            code: "NETWORK_UNREACHABLE".to_string(),
            message: "Project upgrade failed.".to_string(),
            detail: Some("The job already started a mutation, so no Retry is offered.".to_string()),
            action: None,
        }),
        logs: "! Editor 6000.3.0f1 is not installed.\n".into(),
    });
    vm
}

fn notification(id: u64, tone: Tone, label: &str, message: &str) -> NotificationVm {
    NotificationVm {
        id,
        tone,
        label: label.to_string(),
        message: message.to_string(),
        command: None,
        can_run: false,
        state: NotificationActionState::Idle,
    }
}

fn notifications_rail_unread() -> ViewModel {
    let mut vm = projects();

    let mut advisory = notification(
        3,
        Tone::Info,
        "CLI advisory",
        "Unity CLI 1.0.1 is available. Run the upgrade command to update the CLI.",
    );
    advisory.command = Some("unity upgrade --channel stable".to_string());
    advisory.can_run = true;

    vm.shell.notifications = vec![
        advisory,
        notification(
            2,
            Tone::Warning,
            "Warning",
            "The project list came from a cache. Refresh to read the projects again.",
        ),
        notification(
            1,
            Tone::Success,
            "Editor installed",
            "Unity 6000.3.0f1 finished installing.",
        ),
    ];
    vm.shell.unread = 3;
    vm.shell.rail_open = true;

    vm
}

fn notifications_rail_empty() -> ViewModel {
    let mut vm = projects();
    vm.shell.rail_open = true;
    vm
}

/// A rail long enough to scroll, so the gallery shows the scrollbar floating
/// over its reserved lane instead of the cards.
fn notifications_rail_overflow() -> ViewModel {
    let mut vm = projects();

    let mut advisory = notification(
        12,
        Tone::Info,
        "CLI advisory",
        "Unity CLI 1.0.2 is available. Run the upgrade command to update the CLI.",
    );
    advisory.command = Some("unity upgrade --channel stable".to_string());
    advisory.can_run = true;

    vm.shell.notifications = vec![
        advisory,
        notification(
            11,
            Tone::Warning,
            "Warning",
            "The project list came from a cache. Refresh to read the projects again.",
        ),
        notification(
            10,
            Tone::Success,
            "Editor installed",
            "Unity 6000.3.1f1 finished installing.",
        ),
        notification(
            9,
            Tone::Warning,
            "Warning",
            "The template registry was read from a stale snapshot. Refresh to pick up newly published templates.",
        ),
        notification(
            8,
            Tone::Success,
            "Editor installed",
            "Unity 6000.2.1f1 finished installing.",
        ),
        notification(
            7,
            Tone::Warning,
            "Warning",
            "The Editor list came from a cache. Refresh to read the Editors again.",
        ),
        notification(
            6,
            Tone::Success,
            "Project created",
            "rhythm-sampler was created from the Universal 2D template.",
        ),
        notification(
            5,
            Tone::Danger,
            "Editor install failed",
            "Unity 6000.3.2f1 could not be installed. The download stopped mid-way.",
        ),
    ];
    vm.shell.unread = 8;
    vm.shell.rail_open = true;

    vm
}

/// Three entries were present and the newest (id 4) was dismissed. Dismissal
/// removes the entry, so the honest rendered state is the remaining rail.
fn notifications_dismissed() -> ViewModel {
    let mut vm = projects();

    vm.shell.notifications = vec![
        notification(
            3,
            Tone::Warning,
            "Warning",
            "The project list came from a cache. Refresh to read the projects again.",
        ),
        notification(
            2,
            Tone::Success,
            "Editor installed",
            "Unity 6000.3.0f1 finished installing.",
        ),
    ];
    vm.shell.unread = 2;
    vm.shell.rail_open = true;

    vm
}

fn notifications_toast() -> ViewModel {
    let mut vm = projects();
    vm.shell.toast = Some(ToastVm {
        id: 7,
        tone: Tone::Info,
        message: "Unity CLI 1.0.1 is available.".to_string(),
    });
    vm
}

fn notifications_long_message() -> ViewModel {
    let mut vm = projects();

    let mut advisory = notification(
        11,
        Tone::Warning,
        "Warning",
        "The Unity CLI reported that the Editor installation cache is out of date and that the templates registry was read from a stale snapshot, so newly published templates may be missing from the list until the cache is refreshed. Refresh the cache to pick up the latest templates, or keep working with the templates already installed on this machine. No project files were changed, and no Editor installation was interrupted while the cache was being read. The next refresh runs in the background and can be cancelled at any time without losing the current view.",
    );
    advisory.command = Some(
        "unity templates refresh --channel stable --include-preview --cache-dir /home/ada/.cache/unity-rust-hub/templates --format ndjson --no-pager --no-banner --non-interactive".to_string(),
    );

    vm.shell.notifications = vec![advisory];
    vm.shell.unread = 1;
    vm.shell.rail_open = true;

    vm
}

fn notification_action_available() -> ViewModel {
    let mut vm = projects();

    let mut entry = notification(
        21,
        Tone::Warning,
        "PROJECT_BACKUP_MISSING",
        "No backup of this project exists. Create one before upgrading the Editor.",
    );
    entry.command = Some(
        "unity projects backup /home/ada/Games/Orbital --output /home/ada/Backups".to_string(),
    );
    entry.can_run = true;

    vm.shell.notifications = vec![entry];
    vm.shell.unread = 1;
    vm.shell.rail_open = true;

    vm
}

fn notification_confirming() -> ViewModel {
    let mut vm = notification_action_available();

    if let Some(entry) = vm.shell.notifications.first_mut() {
        entry.state = NotificationActionState::Confirming;
    }

    vm
}

fn notification_running() -> ViewModel {
    let mut vm = notification_action_available();

    if let Some(entry) = vm.shell.notifications.first_mut() {
        entry.state = NotificationActionState::Running;
    }

    vm
}

fn notification_failed() -> ViewModel {
    let mut vm = notification_action_available();

    if let Some(entry) = vm.shell.notifications.first_mut() {
        entry.state = NotificationActionState::Failed;
    }

    vm
}

fn notifications_job_stream_advisory() -> ViewModel {
    let mut vm = job_running();

    vm.shell.notifications = vec![notification(
        31,
        Tone::Warning,
        "INSTALLER_DISK_SPACE",
        "Only 6.4 GB is free on the install volume. The Editor install continues, but module downloads may fail.",
    )];
    vm.shell.unread = 1;
    vm.shell.rail_open = true;

    vm
}

fn template_rows() -> Vec<TemplateRowVm> {
    vec![
        TemplateRowVm {
            name: "com.unity.template.urp-blank".to_string(),
            display_name: "Universal 3D".to_string(),
            kind: "CORE".to_string(),
            version: "17.1.0".to_string(),
            status: "ready".to_string(),
            status_tone: Tone::Success,
            installed: true,
            pipeline: Some("URP".to_string()),
        },
        TemplateRowVm {
            name: "com.unity.template.universal-2d".to_string(),
            display_name: "Universal 2D".to_string(),
            kind: "CORE".to_string(),
            version: "6.1.2".to_string(),
            status: "ready".to_string(),
            status_tone: Tone::Success,
            installed: true,
            pipeline: Some("URP · 2D".to_string()),
        },
        TemplateRowVm {
            name: "com.unity.template.hdrp-blank".to_string(),
            display_name: "High Definition 3D".to_string(),
            kind: "CORE".to_string(),
            version: "17.1.1".to_string(),
            status: "upgradable".to_string(),
            status_tone: Tone::Warning,
            installed: true,
            pipeline: Some("HDRP".to_string()),
        },
        TemplateRowVm {
            name: "com.unity.template.mixed-reality".to_string(),
            display_name: "Mixed Reality (MR)".to_string(),
            kind: "CORE".to_string(),
            version: "3.0.0".to_string(),
            status: "downloadable".to_string(),
            status_tone: Tone::Info,
            installed: false,
            pipeline: None,
        },
    ]
}

fn template_detail() -> TemplateDetailVm {
    TemplateDetailVm {
        name: "com.unity.template.urp-blank".to_string(),
        display_name: "Universal 3D".to_string(),
        description: "The URP blank template includes the settings and assets you need to start creating with the Universal Render Pipeline.".to_string(),
        kind: "CORE".to_string(),
        version: "17.1.0".to_string(),
        status: "READY".to_string(),
        installed: true,
        render_pipeline: Some("URP".to_string()),
        packages: vec![
            "com.unity.render-pipelines.universal 17.0.4".to_string(),
            "com.unity.ugui 2.0.0".to_string(),
            "com.unity.inputsystem 1.14.2".to_string(),
        ],
        previous_versions: vec!["17.0.9".to_string(), "17.0.8".to_string()],
    }
}

fn templates() -> ViewModel {
    base(
        Page::Templates,
        PageVm::Templates(TemplatesVm {
            editors: LoadState::Ready(vec!["6000.3.15f1".to_string(), "6000.6.6f1".to_string()]),
            selected_editor: Some("6000.3.15f1".to_string()),
            filter: TemplateKindFilter::All,
            installed_only: false,
            list: LoadState::Ready(template_rows()),
            detail: Some(template_detail()),
            detail_loading: false,
            detail_error: None,
        }),
    )
}

fn templates_empty() -> ViewModel {
    base(
        Page::Templates,
        PageVm::Templates(TemplatesVm {
            editors: LoadState::Ready(vec!["6000.3.15f1".to_string()]),
            selected_editor: Some("6000.3.15f1".to_string()),
            filter: TemplateKindFilter::Custom,
            installed_only: true,
            list: LoadState::Ready(Vec::new()),
            detail: None,
            detail_loading: false,
            detail_error: None,
        }),
    )
}

fn templates_error() -> ViewModel {
    base(
        Page::Templates,
        PageVm::Templates(TemplatesVm {
            editors: LoadState::Ready(vec!["6000.3.15f1".to_string()]),
            selected_editor: Some("6000.3.15f1".to_string()),
            filter: TemplateKindFilter::All,
            installed_only: false,
            list: LoadState::Failed {
                error: UiError {
                    code: "UNEXPECTED_OUTPUT".to_string(),
                    message: "Could not read templates.".to_string(),
                    detail: Some("The CLI returned an unexpected document.".to_string()),
                    action: None,
                },
                previous: None,
            },
            detail: None,
            detail_loading: false,
            detail_error: None,
        }),
    )
}

fn templates_loading() -> ViewModel {
    let mut vm = templates();
    if let PageVm::Templates(templates) = &mut vm.page {
        templates.editors = LoadState::Loading { previous: None };
        templates.list = LoadState::Loading { previous: None };
        templates.detail = None;
    }
    vm
}

fn templates_detail_loading() -> ViewModel {
    let mut vm = templates();
    if let PageVm::Templates(templates) = &mut vm.page {
        templates.detail = None;
        templates.detail_loading = true;
        templates.detail_error = None;
    }
    vm
}

fn templates_detail_error() -> ViewModel {
    let mut vm = templates();
    if let PageVm::Templates(templates) = &mut vm.page {
        templates.detail = None;
        templates.detail_loading = false;
        templates.detail_error = Some(UiError {
            code: "UNEXPECTED_OUTPUT".to_string(),
            message: "Could not read template details.".to_string(),
            detail: Some("The CLI returned an unexpected document.".to_string()),
            action: None,
        });
    }
    vm
}

fn process_rows() -> Vec<ProcessRowVm> {
    vec![
        ProcessRowVm {
            project_path: "/home/ada/Games/Orbital".to_string(),
            project_name: "Orbital".to_string(),
            editor_version: "6000.3.15f1".to_string(),
            pid: Some("4242".to_string()),
            port: Some("7800".to_string()),
            state: "ready".to_string(),
            state_tone: Tone::Success,
            phase: Some("play mode".to_string()),
            play_mode: true,
            frame_count: Some("18420".to_string()),
            pipeline_version: Some("0.9.1-exp.1".to_string()),
            safe_mode: false,
            dialog: None,
            metrics: Some(ProcessMetricsVm {
                cpu: "12.4%".to_string(),
                memory: "1.8 GB".to_string(),
                uptime: "2h 14m".to_string(),
            }),
        },
        ProcessRowVm {
            project_path: "/home/ada/Tools/LevelKit".to_string(),
            project_name: "LevelKit".to_string(),
            editor_version: "2022.3.62f1".to_string(),
            pid: Some("5151".to_string()),
            port: None,
            state: "starting".to_string(),
            state_tone: Tone::Info,
            phase: Some("loading project".to_string()),
            play_mode: false,
            frame_count: Some("12".to_string()),
            pipeline_version: None,
            safe_mode: true,
            dialog: Some("Save changes?".to_string()),
            metrics: Some(ProcessMetricsVm {
                cpu: "—".to_string(),
                memory: "640 MB".to_string(),
                uptime: "18s".to_string(),
            }),
        },
    ]
}

fn process_tree_rows(metrics: bool) -> Vec<ProcessTreeNodeVm> {
    let values = |cpu: &str, memory: &str, uptime: &str| {
        if metrics {
            (
                Some(cpu.to_string()),
                Some(memory.to_string()),
                Some(uptime.to_string()),
            )
        } else {
            (None, None, None)
        }
    };
    let (root_cpu, root_mem, root_up) = values("2.1%", "180 MB", "14m");
    let (cli_cpu, cli_mem, cli_up) = values("0.4%", "28 MB", "2s");
    let (editor_cpu, editor_mem, editor_up) = values("12.4%", "1.8 GB", "2h 14m");
    vec![
        ProcessTreeNodeVm {
            pid: 9001,
            parent_pid: None,
            depth: 0,
            name: "unity-rust-hub".to_string(),
            command: "/home/ada/.local/bin/unity-rust-hub".to_string(),
            cpu: root_cpu,
            memory: root_mem,
            uptime: root_up,
        },
        ProcessTreeNodeVm {
            pid: 9010,
            parent_pid: Some(9001),
            depth: 1,
            name: "unity".to_string(),
            command: "unity status --format json".to_string(),
            cpu: cli_cpu,
            memory: cli_mem,
            uptime: cli_up,
        },
        ProcessTreeNodeVm {
            pid: 4242,
            parent_pid: Some(9010),
            depth: 2,
            name: "Unity".to_string(),
            command: "/home/ada/Unity/Editors/6000.3.15f1/Editor/Unity -projectPath /home/ada/Games/Orbital".to_string(),
            cpu: editor_cpu,
            memory: editor_mem,
            uptime: editor_up,
        },
    ]
}

fn processes() -> ViewModel {
    base(
        Page::Processes,
        PageVm::Processes(ProcessesVm {
            rows: LoadState::Ready(process_rows()),
            metrics_enabled: true,
            pipeline_available: true,
            last_refreshed: Some("14:32:08".to_string()),
            tree: process_tree_rows(true),
            tree_available: true,
        }),
    )
}

fn processes_empty() -> ViewModel {
    base(
        Page::Processes,
        PageVm::Processes(ProcessesVm {
            rows: LoadState::Ready(Vec::new()),
            metrics_enabled: false,
            pipeline_available: false,
            last_refreshed: Some("14:32:08".to_string()),
            tree: Vec::new(),
            tree_available: true,
        }),
    )
}

fn processes_loading() -> ViewModel {
    let mut vm = processes();
    if let PageVm::Processes(processes) = &mut vm.page {
        processes.rows = LoadState::Loading { previous: None };
        processes.metrics_enabled = false;
        processes.pipeline_available = false;
        processes.last_refreshed = None;
    }
    vm
}

fn processes_error() -> ViewModel {
    let mut vm = processes();
    if let PageVm::Processes(processes) = &mut vm.page {
        processes.rows = LoadState::Failed {
            error: UiError {
                code: "UNEXPECTED_OUTPUT".to_string(),
                message: "Could not read running Editors.".to_string(),
                detail: Some("The CLI returned an unexpected document.".to_string()),
                action: None,
            },
            previous: None,
        };
        processes.metrics_enabled = false;
        processes.pipeline_available = false;
        processes.last_refreshed = None;
    }
    vm
}

fn processes_unreachable() -> ViewModel {
    let mut rows = process_rows();
    rows[1].state = "unreachable".to_string();
    rows[1].state_tone = Tone::Danger;
    rows[1].phase = None;
    base(
        Page::Processes,
        PageVm::Processes(ProcessesVm {
            rows: LoadState::Ready(rows),
            metrics_enabled: false,
            pipeline_available: false,
            last_refreshed: Some("14:32:08".to_string()),
            tree: process_tree_rows(false),
            tree_available: true,
        }),
    )
}

fn processes_metrics_unknown() -> ViewModel {
    let mut rows = process_rows();
    for row in &mut rows {
        row.metrics = None;
    }
    base(
        Page::Processes,
        PageVm::Processes(ProcessesVm {
            rows: LoadState::Ready(rows),
            metrics_enabled: true,
            pipeline_available: true,
            last_refreshed: Some("14:32:08".to_string()),
            tree: process_tree_rows(true),
            tree_available: true,
        }),
    )
}

fn new_project_blocked() -> ViewModel {
    let mut vm = new_project(NewProjectStep::Details);
    if let Some(ModalVm::NewProject(state)) = &mut vm.modal {
        state.preflight = NewProjectPreflightVm {
            state: NewProjectPreflightState::Blocked,
            license_ok: false,
            message: Some(
                "Unity reports no active license. Sign in and activate a license before creating a project."
                    .to_string(),
            ),
            can_continue: false,
        };
        state.issues = vec![
            "The target folder already exists and is not empty: /home/ada/Games/OrbitalTwo"
                .to_string(),
        ];
    }
    vm
}

fn new_project_partial() -> ViewModel {
    let mut vm = new_project(NewProjectStep::Result);
    if let Some(ModalVm::NewProject(state)) = &mut vm.modal {
        state.result = Some(NewProjectResultVm {
            success: false,
            path: Some("/home/ada/Games/OrbitalTwo".to_string()),
            summary:
                "The project was created at /home/ada/Games/OrbitalTwo, but 1 setup step(s) failed."
                    .to_string(),
            failed_steps: vec!["cloudLink: NO_CLOUD".to_string()],
        });
    }
    vm
}

fn new_project(step: NewProjectStep) -> ViewModel {
    let mut vm = templates();
    vm.modal = Some(ModalVm::NewProject(Box::new(NewProjectVm {
        step,
        form: unity_hub_model::NewProjectFormVm {
            name: "OrbitalTwo".to_string(),
            parent_dir: "/home/ada/Games".to_string(),
            editor_version: "6000.3.15f1".to_string(),
            architecture: "x86_64".to_string(),
            template: "com.unity.template.urp-blank".to_string(),
            open_after_create: true,
            show_builtin_templates: false,
        },
        editors: LoadState::Ready(vec![NewProjectEditorVm {
            version: "6000.3.15f1".to_string(),
            architecture: "x86_64".to_string(),
            is_default: true,
        }]),
        templates: LoadState::Ready(template_rows()),
        selected_template: Some(template_detail()),
        preflight: NewProjectPreflightVm {
            state: NewProjectPreflightState::Ready,
            license_ok: true,
            message: None,
            can_continue: true,
        },
        issues: Vec::new(),
        command_preview: "unity projects create OrbitalTwo --output-dir /home/ada/Games --editor-version 6000.3.15f1 --template com.unity.template.urp-blank --architecture x86_64 --no-cloud --open --format ndjson --no-pager --no-banner --non-interactive".to_string(),
        result: (step == NewProjectStep::Result).then(|| NewProjectResultVm {
            success: true,
            path: Some("/home/ada/Games/OrbitalTwo".to_string()),
            summary: "Project created at /home/ada/Games/OrbitalTwo.".to_string(),
            failed_steps: Vec::new(),
        }),
        job: None,
    })));
    vm
}

fn template_authoring(mode: TemplateAuthoringMode, existing: bool) -> ViewModel {
    let mut vm = templates();
    vm.modal = Some(ModalVm::TemplateAuthoring(Box::new(TemplateAuthoringVm {
        mode,
        projects: vec![
            "/home/ada/Games/Orbital".to_string(),
            "/home/ada/Tools/LevelKit".to_string(),
        ],
        selected_project: Some("/home/ada/Games/Orbital".to_string()),
        form: TemplateFormVm {
            name: "com.ada.template.orbital".to_string(),
            display_name: "Orbital Starter".to_string(),
            description: "A 3D URP starter with the Orbital scene.".to_string(),
            version: "1.0.0".to_string(),
            output: if mode.is_pack() {
                "/home/ada/Games/orbital-template.tgz".to_string()
            } else {
                "/home/ada/.config/unityhub/templates".to_string()
            },
        },
        overwrite: false,
        overwrite_confirmed: existing,
        can_submit: !existing,
        issues: if existing {
            vec!["The archive already exists. Confirm overwrite to replace it.".to_string()]
        } else {
            Vec::new()
        },
        command_preview: if mode.is_pack() {
            "unity templates pack /home/ada/Games/Orbital --output /home/ada/Games/orbital-template.tgz --name com.ada.template.orbital --display-name 'Orbital Starter'".to_string()
        } else {
            "unity templates create /home/ada/Games/Orbital --name com.ada.template.orbital --display-name 'Orbital Starter'".to_string()
        },
        result: None,
        job: None,
    })));
    vm
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> ViewModel {
        all()
            .into_iter()
            .find(|fixture| fixture.name == name)
            .map(|fixture| fixture.view_model)
            .unwrap_or_else(|| panic!("missing fixture: {name}"))
    }

    #[test]
    fn screen_state_fixtures_cover_loading_empty_error_and_loaded() {
        let names: Vec<_> = all().into_iter().map(|f| f.name).collect();
        for name in [
            "Editors",
            "Editors · loading",
            "Editors · empty",
            "Editors · error",
            "Projects",
            "Projects · loading",
            "Projects · empty",
            "Projects · error",
            "Projects · missing folder",
            "Templates",
            "Templates · loading",
            "Templates · empty",
            "Templates · error",
            "Templates · detail loading",
            "Templates · detail error",
            "Processes",
            "Processes · loading",
            "Processes · empty",
            "Processes · error",
            "Changelog",
            "Changelog · not loaded",
            "Changelog · loading",
            "Changelog · empty",
            "Changelog · error",
            "Skills",
            "Skills · loading",
            "Skills · empty",
            "Skills · error",
            "Diagnostics",
            "Diagnostics · loading",
            "Diagnostics · fully failed",
            "Toolchain · three tools",
            "Toolchain · loading",
            "Toolchain · load error",
            "Settings",
        ] {
            assert!(names.contains(&name), "missing fixture: {name}");
        }
    }

    #[test]
    fn upgrade_cloud_choice_fixture_keeps_the_choice_and_the_input() {
        let vm = fixture("Modal · project upgrade (cloud choice)");
        let Some(ModalVm::UpgradeProject(upgrade)) = vm.modal else {
            panic!("the fixture needs the upgrade modal")
        };

        assert!(upgrade.cloud_choice_required);
        assert_eq!(upgrade.cloud_choice, UpgradeCloudChoice::ExistingCloud);
        assert_eq!(upgrade.cloud_project, "My Team Project");
        assert!(upgrade.can_upgrade);
        let error = upgrade.error.as_ref().expect("the failed attempt");
        assert_eq!(error.code, "CLOUD_CHOICE_REQUIRED");
        let action = error.action.as_ref().expect("the command action");
        assert_eq!(action.kind, ErrorActionKind::ShowCommand);
        assert!(action.command.is_some());
    }

    #[test]
    fn toolchain_fixtures_cover_the_three_cards_and_states() {
        let names: Vec<_> = all().into_iter().map(|f| f.name).collect();
        for name in [
            "Toolchain · three tools",
            "Toolchain · one missing",
            "Toolchain · update available",
            "Toolchain · up to date with release link",
        ] {
            assert!(names.contains(&name), "missing {name}");
        }
    }

    #[test]
    fn toolchain_up_to_date_fixture_offers_the_release_page() {
        let vm = fixture("Toolchain · up to date with release link");
        let PageVm::Toolchain(page) = vm.page else {
            panic!("toolchain")
        };
        let github = &page.tools[2];
        // The read-only review of a current tool: the label the button
        // renders, and the release link the check still returned.
        assert!(matches!(
            &github.update.state,
            LoadState::Ready(ToolUpdateInfoVm::UpToDate { .. })
        ));
        assert!(github.update.can_review);
        assert_eq!(github.update.review_label, "Review latest notes");
        assert!(github.release_url.is_some());
    }

    #[test]
    fn tool_update_fixtures_cover_breaking_copy_only_and_errors() {
        let names: Vec<_> = all().into_iter().map(|f| f.name).collect();
        for name in [
            "Toolchain update · breaking changes",
            "Toolchain update · copy-only method",
            "Toolchain update · notes error",
            "Toolchain update · raw fallback",
        ] {
            assert!(names.contains(&name), "missing {name}");
        }
    }

    #[test]
    fn tool_update_fixtures_carry_the_decided_states() {
        let copy_only = fixture("Toolchain update · copy-only method");
        let Some(ModalVm::ToolUpdate(copy_only)) = copy_only.modal else {
            panic!("the copy-only fixture needs the update modal")
        };
        // The exact plan the controller builds for a pacman-owned gh: the
        // tool, the method, the copy-only command, and the shared blocked
        // reason. YouTrack can never produce this shape.
        assert_eq!(copy_only.tool, ToolId::GitHub);
        assert_eq!(copy_only.method.as_deref(), Some("pacman"));
        assert_eq!(
            copy_only.command.as_deref(),
            Some("sudo pacman -S --needed github-cli")
        );
        assert_eq!(copy_only.command_kind, ToolCommandKindVm::Copy);
        assert_eq!(copy_only.command_note, None);
        assert!(!copy_only.can_apply);
        assert_eq!(
            copy_only.blocked_reason.as_deref(),
            Some("This update only runs outside the Hub; copy the command instead.")
        );

        // Unity has no per-release URL, so its dialogs never offer the
        // release page.
        let breaking = fixture("Toolchain update · breaking changes");
        let Some(ModalVm::ToolUpdate(breaking)) = breaking.modal else {
            panic!("the breaking fixture needs the update modal")
        };
        assert_eq!(breaking.tool, ToolId::Unity);
        assert_eq!(breaking.release_url, None);
        let ready = breaking.notes.data().expect("the breaking notes are ready");
        assert!(ready.releases.iter().all(|release| release.url.is_none()));

        let running = fixture("Toolchain update · running");
        let Some(ModalVm::ToolUpdate(running)) = running.modal else {
            panic!("the running fixture needs the update modal")
        };
        assert!(running.job_running);
        assert!(!running.can_apply);
        assert!(running.blocked_reason.is_some());
    }

    #[test]
    fn toolchain_fixture_has_three_tools() {
        let vm = fixture("Toolchain · three tools");
        let PageVm::Toolchain(page) = vm.page else {
            panic!("toolchain")
        };
        assert_eq!(page.tools.len(), 3);
        assert_eq!(page.tools[0].id, ToolId::Unity);
        assert_eq!(page.tools[2].id, ToolId::GitHub);
    }

    #[test]
    fn toolchain_auth_attention_fixture_covers_the_stale_unity_session() {
        let vm = fixture("Toolchain · auth attention");
        let PageVm::Toolchain(page) = vm.page else {
            panic!("toolchain")
        };

        assert_eq!(page.auth_attention, 2);
        let unity = &page.tools[0];
        let LoadState::Ready(info) = &unity.auth.state else {
            panic!("the Unity sign-in state should be ready")
        };
        assert_eq!(info.accounts.len(), 1);
        assert_eq!(info.accounts[0].status, "stale");
        assert_eq!(info.accounts[0].tone, Tone::Warning);
        assert_eq!(unity.sign_in_command, "unity auth login");
    }

    #[test]
    fn toolchain_one_missing_fixture_hides_the_network_rows() {
        let vm = fixture("Toolchain · one missing");
        let PageVm::Toolchain(page) = vm.page else {
            panic!("toolchain")
        };
        let youtrack = &page.tools[1];
        // The controller shape for a missing tool: the identity says not
        // installed, both network rows stay Idle, and the install hint is
        // the card's only extra content.
        assert!(matches!(
            &youtrack.identity,
            LoadState::Ready(identity) if !identity.installed
        ));
        assert!(matches!(youtrack.update.state, LoadState::Idle));
        assert!(matches!(youtrack.auth.state, LoadState::Idle));
        assert!(youtrack.install_command.is_some());
        assert_eq!(page.installed, 2);
    }

    fn only_entry(view_model: &ViewModel) -> &NotificationVm {
        view_model
            .shell
            .notifications
            .first()
            .expect("fixture should carry one notification")
    }

    #[test]
    fn rail_unread_fixture_sets_the_badge_and_entries() {
        let vm = fixture("Notifications · rail unread");

        assert!(vm.shell.rail_open);
        assert_eq!(vm.shell.unread, 3);
        assert_eq!(vm.shell.notifications.len(), 3);
        assert!(vm.shell.toast.is_none());

        assert_eq!(
            vm.shell.notifications[0].state,
            NotificationActionState::Idle
        );
        assert!(vm.shell.notifications[0].can_run);
        assert!(vm.shell.notifications[0].command.is_some());
        assert_eq!(vm.shell.notifications[1].tone, Tone::Warning);
        assert!(vm.shell.notifications[1].command.is_none());
        assert_eq!(vm.shell.notifications[2].tone, Tone::Success);
    }

    #[test]
    fn rail_empty_fixture_is_open_without_entries() {
        let vm = fixture("Notifications · rail empty");

        assert!(vm.shell.rail_open);
        assert_eq!(vm.shell.unread, 0);
        assert!(vm.shell.notifications.is_empty());
        assert!(vm.shell.toast.is_none());
    }

    #[test]
    fn dismissed_fixture_drops_the_dismissed_entry() {
        let vm = fixture("Notifications · dismissed");

        assert!(vm.shell.rail_open);
        assert_eq!(vm.shell.unread, 2);
        assert!(vm.shell.toast.is_none());

        let ids: Vec<u64> = vm
            .shell
            .notifications
            .iter()
            .map(|entry| entry.id)
            .collect();
        assert_eq!(ids, vec![3, 2], "the two survivors keep their order");
        assert!(
            !ids.contains(&4),
            "the dismissed entry is gone from the rail"
        );
    }

    #[test]
    fn toast_fixture_shows_one_information_toast() {
        let vm = fixture("Notifications · toast");

        assert!(!vm.shell.rail_open);
        assert_eq!(vm.shell.unread, 0);
        assert!(vm.shell.notifications.is_empty());

        let toast = vm.shell.toast.expect("toast fixture should carry a toast");
        assert_eq!(toast.tone, Tone::Info);
        assert!(!toast.message.is_empty());
    }

    #[test]
    fn long_message_fixture_keeps_the_full_text_and_command() {
        let vm = fixture("Notifications · long message");

        assert!(vm.shell.rail_open);

        let entry = only_entry(&vm);
        assert!(
            entry.message.chars().count() >= 400,
            "message is too short: {}",
            entry.message.chars().count()
        );

        let command = entry.command.as_deref().expect("fixture needs a command");
        assert!(command.chars().count() > 80);
        assert!(
            command.contains("/home/ada/.cache/unity-rust-hub/templates"),
            "the fixture needs an unspaced token wider than the inset"
        );
    }

    #[test]
    fn action_fixtures_cover_every_state() {
        let available = fixture("Notification · action available");
        let entry = only_entry(&available);
        assert_eq!(entry.state, NotificationActionState::Idle);
        assert!(entry.can_run);
        assert!(entry.command.is_some());

        let confirming = fixture("Notification · confirming");
        assert_eq!(
            only_entry(&confirming).state,
            NotificationActionState::Confirming
        );

        let running = fixture("Notification · running");
        assert_eq!(only_entry(&running).state, NotificationActionState::Running);

        let failed = fixture("Notification · failed");
        assert_eq!(only_entry(&failed).state, NotificationActionState::Failed);
        assert!(only_entry(&failed).command.is_some());
    }

    #[test]
    fn job_stream_fixture_has_a_warning_and_a_running_job() {
        let vm = fixture("Notifications · job-stream advisory");

        assert!(vm.shell.rail_open);
        assert_eq!(vm.shell.unread, 1);
        assert_eq!(only_entry(&vm).tone, Tone::Warning);

        let job = vm.shell.job.as_ref().expect("fixture needs a job");
        assert_eq!(job.phase, JobPhase::Running);
    }

    #[test]
    fn running_job_long_log_fixture_overflows_the_log_inset() {
        let vm = fixture("Job · running long log");
        let job = vm.shell.job.as_ref().expect("fixture needs a job");

        assert_eq!(job.phase, JobPhase::Running);

        // job_view renders the log at MONO size with line_height(1.55) inside
        // a 160 px scrollable inset; make sure the fixture actually overflows.
        let lines = job.logs.lines().count();
        let line_height = crate::tokens::font::MONO * 1.55;
        let content_height = lines as f32 * line_height;
        assert!(
            content_height > 160.0,
            "fixture log is {content_height:.1} px tall ({lines} lines), not over 160 px"
        );
    }
    #[test]
    fn toolchain_unity_missing_fixture_uses_the_install_button_state() {
        let vm = fixture("Toolchain · Unity missing");
        let PageVm::Toolchain(toolchain) = vm.page else {
            panic!("expected Toolchain page");
        };
        let unity = &toolchain.tools[0];
        assert!(matches!(
            &unity.identity,
            LoadState::Ready(identity) if !identity.installed
        ));
        assert!(
            unity.install_command.is_none(),
            "missing Unity uses the Install Unity CLI button, not the Overview text hint"
        );
    }
}
