use iced::widget::Widget as _;
use iced::widget::{column, container, row, space};
use iced::{Center, Element, Fill};

use unity_hub_model::{
    CliUpdateFlowVm, LicenseVm, LoadState, Tone, ToolAuthInfoVm, ToolAuthRowVm, ToolCardVm, ToolId,
    ToolIdentityVm, ToolUpdateInfoVm, ToolchainVm, UiAction,
};

use crate::components::{
    action_tooltip, badge, button, caption, card_with, detail_column, detail_mono, divider, empty,
    error_text, hint, icon_button, loading, mono, page_header, refresh_button, stat_strip,
    status_label, ButtonKind, COMPACT,
};
use crate::fonts;
use crate::icons;
use crate::theme;
use crate::tokens::{font, spacing};
use crate::ui::text;

pub fn view(vm: &ToolchainVm) -> Element<'_, UiAction> {
    column![
        page_header(
            "Toolchain",
            "Version, updates, and sign-in state for the CLIs this Hub drives.",
            Some(refresh_button()),
        ),
        summary(vm),
        cards(vm),
    ]
    .spacing(spacing::SECTION)
    .boxed()
}

fn summary(vm: &ToolchainVm) -> Element<'_, UiAction> {
    stat_strip(vec![
        (
            format!("{} of {}", vm.installed, vm.tools.len()),
            "Tools installed".to_string(),
            None,
        ),
        (
            vm.updates.to_string(),
            "Updates available".to_string(),
            (vm.updates > 0).then_some(Tone::Warning),
        ),
        (
            vm.auth_attention.to_string(),
            "Sign-in needs attention".to_string(),
            (vm.auth_attention > 0).then_some(Tone::Danger),
        ),
    ])
}

fn cards(vm: &ToolchainVm) -> Element<'_, UiAction> {
    let mut cards = column![].spacing(spacing::SECTION).width(Fill);
    for tool in &vm.tools {
        cards = cards.push(tool_card(tool, vm));
    }
    cards.boxed()
}

fn tool_card<'a>(tool: &'a ToolCardVm, vm: &'a ToolchainVm) -> Element<'a, UiAction> {
    let job_running = vm.job_running;
    let is_unity = tool.id == ToolId::Unity;
    // The spec's missing state is the whole answer for the card: no update
    // or sign-in row exists for a tool the machine does not have, so the
    // install hint is the card's only content below the summary.
    let missing = matches!(
        &tool.identity,
        LoadState::Ready(identity) if !identity.installed
    );

    let mut body = column![text(tool.summary.as_str())
        .size(font::BODY)
        .style(theme::muted_text),]
    .spacing(spacing::CARD_GAP)
    .width(Fill);

    body = body.push(identity_section(tool));
    if !missing {
        body = body.push(divider());
        if is_unity {
            body = body.push(unity_update_section(tool, &vm.unity_update_flow));
        } else {
            body = body.push(update_section(tool, job_running));
        }
        body = body.push(divider());
        body = body.push(auth_section(tool));
        if is_unity {
            body = body.push(divider());
            body = body.push(license_section(&vm.license));
        }
    }

    card_with(tool.name.as_str(), trailing(tool), body.boxed())
}

/// The card header badges: the tool's version and its installed state.
fn trailing(tool: &ToolCardVm) -> Element<'static, UiAction> {
    let (version, status) = match &tool.identity {
        LoadState::Idle => (
            badge("Not checked", Tone::Neutral),
            status_label("unknown", Tone::Neutral),
        ),
        LoadState::Loading { .. } => (
            badge("Checking…", Tone::Neutral),
            status_label("reading version", Tone::Neutral),
        ),
        LoadState::Failed { .. } => (
            badge("Unknown", Tone::Neutral),
            status_label("unavailable", Tone::Danger),
        ),
        LoadState::Ready(identity) if identity.version_error.is_some() => (
            badge(
                identity
                    .version
                    .clone()
                    .unwrap_or_else(|| "Unknown".to_string()),
                Tone::Neutral,
            ),
            status_label("version unavailable", Tone::Warning),
        ),
        LoadState::Ready(identity) if identity.installed => (
            badge(
                identity
                    .version
                    .clone()
                    .unwrap_or_else(|| "Unknown".to_string()),
                Tone::Neutral,
            ),
            status_label("installed", Tone::Success),
        ),
        LoadState::Ready(_) => (
            badge("Not installed", Tone::Neutral),
            status_label("not installed", Tone::Danger),
        ),
    };

    row![version, status].spacing(8).align_y(Center).boxed()
}

fn identity_section<'a>(tool: &'a ToolCardVm) -> Element<'a, UiAction> {
    match &tool.identity {
        LoadState::Idle => loading("Reading version…"),
        LoadState::Loading { previous } => {
            let mut body = column![loading("Reading version…")].spacing(12);
            if let Some(identity) = previous {
                body = body.push(identity_ready(tool, identity));
            }
            body.boxed()
        }
        LoadState::Failed { error, previous } => {
            let mut body = column![error_text(error)].spacing(12);
            if let Some(identity) = previous {
                body = body.push(identity_ready(tool, identity));
            }
            body = body.push(refresh_all_button());
            body.boxed()
        }
        LoadState::Ready(identity) => identity_ready(tool, identity),
    }
}

fn identity_ready<'a>(tool: &'a ToolCardVm, identity: &'a ToolIdentityVm) -> Element<'a, UiAction> {
    if !identity.installed {
        let mut body = column![empty(
            "Not installed",
            "This Hub reads the tool from PATH. Install it, then refresh this page to see its version.",
        )]
        .spacing(12)
        .width(Fill);

        if tool.id == ToolId::Unity {
            body = body.push(
                button("Install Unity CLI", ButtonKind::Primary)
                    .on_press(UiAction::OpenInstallCli)
                    .boxed(),
            );
        } else if let Some(command) = &tool.install_command {
            body = body.push(install_command_row(command));
        }

        return body.boxed();
    }

    if tool.id == ToolId::Unity {
        let version = identity.version.as_deref().unwrap_or("Not reported");
        let channel = identity.channel.as_deref().unwrap_or("Not reported");
        let platform = identity.platform.as_deref().unwrap_or("Not reported");
        let runtime = identity.runtime.as_deref().unwrap_or("Not reported");
        let executable = identity.path.as_deref().unwrap_or("Not reported");
        let resolved_via = identity.detail.as_deref().unwrap_or("Not reported");
        let install_path = identity.install_path.as_deref().unwrap_or("Not reported");
        let build_date = identity.build_date.as_deref().unwrap_or("Not reported");
        let mut body = column![
            row![
                detail_column("Version", version),
                detail_column("Channel", channel),
            ]
            .spacing(24),
            row![
                detail_column("Platform", platform),
                detail_column("Runtime", runtime),
            ]
            .spacing(24),
            row![
                detail_mono("Executable", executable),
                detail_column("Resolved via", resolved_via),
            ]
            .spacing(24),
            row![
                detail_mono("Editor install path", install_path),
                detail_column("Build date", build_date),
            ]
            .spacing(24),
        ]
        .spacing(14)
        .width(Fill);
        if let Some(error) = &identity.version_error {
            body = body.push(error_text(error));
        }
        return body.boxed();
    }

    let version = identity.version.as_deref().unwrap_or("Not reported");
    let path = identity.path.as_deref().unwrap_or("Not reported");
    let mut body = column![
        row![
            detail_column("Version", version),
            detail_column(
                "Channel",
                identity.channel.as_deref().unwrap_or("Not reported"),
            ),
        ]
        .spacing(24),
        detail_mono("Path", path),
    ]
    .spacing(14)
    .width(Fill);

    if let Some(detail) = &identity.detail {
        body = body.push(hint(detail.as_str()));
    }
    if let Some(error) = &identity.version_error {
        body = body.push(error_text(error));
    }

    body.boxed()
}

fn install_command_row<'a>(command: &'a str) -> Element<'a, UiAction> {
    row![
        container(mono(command)).width(Fill),
        action_tooltip(
            icon_button(icons::COPY, "Copy install command", ButtonKind::Secondary)
                .padding(COMPACT),
            "Copy install command",
            Some(UiAction::CopyText(command.to_string())),
        ),
    ]
    .spacing(12)
    .align_y(Center)
    .boxed()
}

/// The identity row's escape hatch: identity reads are local and cheap, so a
/// failed probe falls back to re-reading every card rather than inventing a
/// per-tool identity retry the page has no action for.
fn refresh_all_button() -> Element<'static, UiAction> {
    action_tooltip(
        icon_button(icons::REFRESH, "Retry", ButtonKind::Secondary).padding(COMPACT),
        "Retry all tools",
        Some(UiAction::RefreshToolchain),
    )
}

/// A failed update or sign-in row re-reads only its own tool's pair; the
/// other cards and the release-notes cache are left exactly as they are.
fn retry_button(tool: ToolId) -> Element<'static, UiAction> {
    action_tooltip(
        icon_button(icons::REFRESH, "Retry", ButtonKind::Secondary).padding(COMPACT),
        "Retry update check",
        Some(UiAction::RetryToolNetwork(tool)),
    )
}

fn update_section<'a>(tool: &'a ToolCardVm, job_running: bool) -> Element<'a, UiAction> {
    match &tool.update.state {
        LoadState::Idle => column![caption("Update"), hint("The update check has not run yet."),]
            .spacing(8)
            .boxed(),
        LoadState::Loading { previous } => {
            let mut body = column![caption("Update"), loading("Checking for updates…")].spacing(8);
            if let Some(info) = previous {
                body = body.push(update_ready(tool, info, job_running));
            }
            body.boxed()
        }
        LoadState::Failed { error, previous } => {
            let mut body = column![caption("Update"), error_text(error)].spacing(8);
            if let Some(info) = previous {
                body = body.push(update_ready(tool, info, job_running));
            }
            body = body.push(retry_button(tool.id));
            body.boxed()
        }
        LoadState::Ready(info) => update_ready(tool, info, job_running),
    }
}

fn update_ready<'a>(
    tool: &'a ToolCardVm,
    info: &'a ToolUpdateInfoVm,
    job_running: bool,
) -> Element<'a, UiAction> {
    // The label comes from the view model, so the button always names the
    // action the state supports: "Review update" for an available release,
    // "Review latest notes" for a tool already current.
    let review = button(tool.update.review_label.as_str(), ButtonKind::Secondary)
        .on_press_maybe(
            (tool.update.can_review && !job_running).then_some(UiAction::ReviewToolUpdate(tool.id)),
        )
        .padding(COMPACT);

    let mut line = match info {
        ToolUpdateInfoVm::UpToDate { latest, .. } => row![
            caption("Update"),
            badge("Up to date", Tone::Success),
            text(format!("Latest {latest}"))
                .size(font::SMALL)
                .style(theme::muted_text),
        ],
        ToolUpdateInfoVm::Available {
            current, latest, ..
        } => row![
            caption("Update"),
            badge("Update available", Tone::Warning),
            text(format!("{current} → {latest}"))
                .size(font::SMALL)
                .font(fonts::mono())
                .style(theme::muted_text),
        ],
    }
    .spacing(10)
    .align_y(Center);

    line = line.push(space().width(Fill).boxed());
    line = line.push(review.boxed());
    if let Some(url) = &tool.release_url {
        line = line.push(action_tooltip(
            icon_button(icons::EXTERNAL_LINK, "Release page", ButtonKind::Secondary)
                .padding(COMPACT),
            "Open release page",
            Some(UiAction::OpenExternalUrl(url.clone())),
        ));
    }

    line.boxed()
}

fn unity_update_section<'a>(
    tool: &'a ToolCardVm,
    flow: &'a CliUpdateFlowVm,
) -> Element<'a, UiAction> {
    let status: Element<'a, UiAction> = match &tool.update.state {
        LoadState::Idle => hint("The update check has not run yet."),
        LoadState::Loading { previous } => match previous {
            Some(info) => column![loading("Checking for updates…"), update_summary(info)]
                .spacing(8)
                .boxed(),
            None => loading("Checking for updates…"),
        },
        LoadState::Failed { error, previous } => {
            let mut body = column![error_text(error)].spacing(8);
            if let Some(info) = previous {
                body = body.push(update_summary(info));
            }
            body = body.push(retry_button(tool.id));
            body.boxed()
        }
        LoadState::Ready(info) => update_summary(info),
    };

    column![caption("Update"), status, super::cli_update::flow(flow),]
        .spacing(8)
        .width(Fill)
        .boxed()
}

fn update_summary(info: &ToolUpdateInfoVm) -> Element<'static, UiAction> {
    match info {
        ToolUpdateInfoVm::UpToDate { latest, .. } => row![
            badge("Up to date", Tone::Success),
            text(format!("Latest {latest}"))
                .size(font::SMALL)
                .style(theme::muted_text),
        ]
        .spacing(10)
        .align_y(Center)
        .boxed(),
        ToolUpdateInfoVm::Available {
            current, latest, ..
        } => row![
            badge("Update available", Tone::Warning),
            text(format!("{current} → {latest}"))
                .size(font::SMALL)
                .font(fonts::mono())
                .style(theme::muted_text),
        ]
        .spacing(10)
        .align_y(Center)
        .boxed(),
    }
}

fn license_section<'a>(license: &'a LoadState<LicenseVm>) -> Element<'a, UiAction> {
    let mut body = column![caption("License")].spacing(8).width(Fill);
    match license {
        LoadState::Idle => {
            body = body.push(hint("The license state has not been read yet."));
        }
        LoadState::Loading { previous } => {
            body = body.push(loading("Reading license state…"));
            if let Some(previous) = previous {
                body = body.push(license_ready(previous));
            }
        }
        LoadState::Failed { error, previous } => {
            body = body.push(error_text(error));
            if let Some(previous) = previous {
                body = body.push(license_ready(previous));
            }
        }
        LoadState::Ready(license) => {
            body = body.push(license_ready(license));
        }
    }
    body.boxed()
}

fn license_ready<'a>(license: &'a LicenseVm) -> Element<'a, UiAction> {
    match license {
        LicenseVm::Idle => hint("The license state has not been read yet."),
        LicenseVm::Failed(error) => hint(format!("License unavailable: {}", error.message)),
        LicenseVm::Ready { active, licenses } => {
            let mut body = column![row![
                text("Licenses")
                    .size(font::SMALL)
                    .style(theme::faint_text)
                    .width(Fill),
                if *active {
                    status_label("active", Tone::Success)
                } else {
                    status_label("inactive", Tone::Danger)
                },
            ]
            .align_y(Center)
            .width(Fill)]
            .spacing(6)
            .width(Fill);
            if licenses.is_empty() {
                body = body.push(hint("No licenses reported."));
            } else {
                for row in licenses {
                    body = body.push(
                        row![
                            text(row.product.as_str())
                                .size(font::BODY_LARGE)
                                .font(fonts::medium())
                                .width(Fill),
                            badge(row.kind.clone(), Tone::Neutral),
                        ]
                        .spacing(8)
                        .align_y(Center)
                        .boxed(),
                    );
                }
            }
            body.boxed()
        }
    }
}

fn auth_section<'a>(tool: &'a ToolCardVm) -> Element<'a, UiAction> {
    match &tool.auth.state {
        LoadState::Idle => column![
            caption("Sign-in"),
            hint("The sign-in state has not been read yet."),
        ]
        .spacing(8)
        .boxed(),
        LoadState::Loading { previous } => {
            let mut body =
                column![caption("Sign-in"), loading("Reading sign-in state…")].spacing(8);
            if let Some(info) = previous {
                body = body.push(auth_ready(tool, info));
            }
            body.boxed()
        }
        LoadState::Failed { error, previous } => {
            let mut body = column![caption("Sign-in"), error_text(error)].spacing(8);
            if let Some(info) = previous {
                body = body.push(auth_ready(tool, info));
            }
            body = body.push(retry_button(tool.id));
            body.boxed()
        }
        LoadState::Ready(info) => auth_ready(tool, info),
    }
}

fn auth_ready<'a>(tool: &'a ToolCardVm, info: &'a ToolAuthInfoVm) -> Element<'a, UiAction> {
    let mut body = column![caption("Sign-in")].spacing(8).width(Fill);

    if info.accounts.is_empty() {
        body = body.push(
            row![
                status_label("Not signed in", Tone::Neutral),
                space().width(Fill),
                action_tooltip(
                    icon_button(icons::COPY, "Copy sign-in command", ButtonKind::Secondary)
                        .padding(COMPACT),
                    "Copy sign-in command",
                    Some(UiAction::CopyText(tool.sign_in_command.clone())),
                ),
            ]
            .spacing(12)
            .align_y(Center)
            .boxed(),
        );
        body = body.push(hint(format!(
            "Sign in with `{}`. The app never runs it for you.",
            tool.sign_in_command
        )));
    } else {
        for account in &info.accounts {
            body = body.push(account_row(account));
        }
        // A saved session the tool calls stale, expired, or invalid is the
        // one case where an account row needs an action beside it. Auth on
        // this page is display + copy-login, so the card offers the tool's
        // own command instead of inventing an in-app login flow.
        if let Some(prompt) = sign_in_prompt(&tool.sign_in_command, info) {
            body = body.push(
                row![
                    hint(prompt),
                    space().width(Fill),
                    action_tooltip(
                        icon_button(icons::COPY, "Copy sign-in command", ButtonKind::Secondary)
                            .padding(COMPACT),
                        "Copy sign-in command",
                        Some(UiAction::CopyText(tool.sign_in_command.clone())),
                    ),
                ]
                .spacing(12)
                .align_y(Center)
                .boxed(),
            );
        }
    }

    body.boxed()
}

/// The copy-login prompt for a card with an account that needs attention.
///
/// `authenticated` and `not configured` rows need nothing; only the states
/// that map to a warning or danger tone (stale, expired, invalid) do.
fn sign_in_prompt(command: &str, info: &ToolAuthInfoVm) -> Option<String> {
    info.accounts
        .iter()
        .any(|account| matches!(account.tone, Tone::Warning | Tone::Danger))
        .then(|| format!("Sign in again with `{command}`. The app never runs it for you."))
}

fn account_row(account: &ToolAuthRowVm) -> Element<'_, UiAction> {
    let mut details = column![row![
        text(account.host.as_str())
            .size(font::BODY_LARGE)
            .font(fonts::medium()),
        text(account.login.as_str())
            .size(font::SMALL)
            .style(theme::faint_text),
    ]
    .spacing(8)
    .align_y(Center)]
    .spacing(3)
    .width(Fill);

    if let Some(detail) = &account.detail {
        details = details.push(hint(detail.as_str()));
    }

    let mut line = row![status_label(account.status.clone(), account.tone), details]
        .spacing(12)
        .align_y(iced::Alignment::Start);

    if account.active {
        line = line.push(badge("active", Tone::Success));
    }

    line.boxed()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth_info(tones: &[Tone]) -> ToolAuthInfoVm {
        ToolAuthInfoVm {
            configured: !tones.is_empty(),
            accounts: tones
                .iter()
                .map(|tone| ToolAuthRowVm {
                    host: "example.com".to_string(),
                    login: "ada".to_string(),
                    active: true,
                    status: "x".to_string(),
                    tone: *tone,
                    detail: None,
                })
                .collect(),
        }
    }

    #[test]
    fn stale_and_rejected_sessions_offer_the_copy_login_prompt() {
        let stale = sign_in_prompt("unity auth login", &auth_info(&[Tone::Warning]))
            .expect("a stale session needs a sign-in prompt");
        assert!(stale.contains("`unity auth login`"), "{stale}");

        let rejected = sign_in_prompt("youtrack auth login", &auth_info(&[Tone::Danger]));
        assert!(
            rejected.is_some(),
            "an invalid token needs a sign-in prompt"
        );
    }

    #[test]
    fn healthy_sessions_do_not_offer_a_sign_in_prompt() {
        assert!(sign_in_prompt("gh auth login", &auth_info(&[Tone::Success])).is_none());
        assert!(sign_in_prompt("gh auth login", &auth_info(&[])).is_none());
    }
}
