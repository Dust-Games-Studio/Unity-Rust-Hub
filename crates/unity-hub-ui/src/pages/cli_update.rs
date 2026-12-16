use iced::widget::Widget as _;
use iced::widget::{column, container, row, space};
use iced::{Center, Element, Fill, Length};

use unity_hub_model::{CliChangelogVm, CliUpdateFlowVm, LoadState, UiAction};

use crate::components::{
    button, caption, command_block, divider, error_text, field_label, hint, icon_button, loading,
    scroll, segmented, text_input, ButtonKind,
};
use crate::fonts;
use crate::icons;
use crate::theme;
use crate::tokens::font;
use crate::ui::text;

/// The Unity CLI self-update surface, shared between the Toolchain Unity card
/// (and Overview until it is removed in the next task).
pub fn flow(vm: &CliUpdateFlowVm) -> Element<'_, UiAction> {
    let channel_picker = segmented(
        vm.channel_options
            .iter()
            .map(|channel| {
                (
                    channel.clone(),
                    &vm.channel == channel,
                    UiAction::CliUpdateChannelChanged(channel.clone()),
                )
            })
            .collect(),
    );

    let mut body = column![
        divider(),
        caption("Update the Unity CLI"),
        row![
            column![
                field_label("Target version"),
                text_input("latest or 1.0.0-beta.18", &vm.target_input)
                    .on_input(UiAction::CliUpdateTargetChanged),
            ]
            .spacing(6)
            .width(Fill),
            column![field_label("Channel"), channel_picker,].spacing(6),
        ]
        .spacing(16),
        hint("The target release notes must load before Apply is enabled. Empty target means the newest release on the channel."),
        row![
            button("Load release notes", ButtonKind::Secondary)
                .on_press(UiAction::LoadCliUpdateChangelog),
            button("Preview (--dry-run)", ButtonKind::Ghost).on_press(UiAction::PreviewCliUpdate),
            space().width(Fill),
            icon_button(icons::CIRCLE_ARROW_UP, "Apply update", ButtonKind::Primary)
                .on_press_maybe(vm.can_apply.then_some(UiAction::StartCliUpdate)),
            button("Roll back…", ButtonKind::Ghost).on_press(UiAction::OpenCliRollback),
        ]
        .spacing(8)
        .align_y(Center),
        command_block(vm.apply_command.as_str()),
    ]
    .spacing(12);

    body = body.push(changelog_state(vm));
    body = body.push(dry_run_state(vm));

    if let Some(reason) = &vm.apply_blocked_reason {
        body = body.push(hint(reason.as_str()));
    }

    body.boxed()
}

fn changelog_state(vm: &CliUpdateFlowVm) -> Element<'_, UiAction> {
    match &vm.changelog {
        LoadState::Idle => hint(format!(
            "Release notes not loaded. Runs `{}`.",
            vm.changelog_command
        )),
        LoadState::Loading { previous } => match previous {
            Some(notes) => column![loading("Loading release notes…"), changelog_ready(notes)]
                .spacing(10)
                .boxed(),
            None => loading("Loading target release notes…"),
        },
        LoadState::Failed { error, .. } => error_text(error),
        LoadState::Ready(notes) => changelog_ready(notes),
    }
}

fn changelog_ready(notes: &CliChangelogVm) -> Element<'_, UiAction> {
    container(
        column![
            caption(format!("Release notes · {}", notes.version)),
            container(scroll(
                text(notes.text.as_str())
                    .size(font::BODY)
                    .line_height(1.5)
                    .style(theme::muted_text)
            ))
            .height(Length::Fit.max(180.0))
            .width(Fill)
            .padding(12)
            .style(theme::inset),
        ]
        .spacing(8),
    )
    .width(Fill)
    .boxed()
}

fn dry_run_state(vm: &CliUpdateFlowVm) -> Element<'_, UiAction> {
    match &vm.dry_run {
        LoadState::Idle => space().height(0).boxed(),
        LoadState::Loading { previous } => match previous {
            Some(text) => column![loading("Previewing…"), dry_run_ready(text)]
                .spacing(8)
                .boxed(),
            None => loading("Previewing the update…"),
        },
        LoadState::Failed { error, .. } => error_text(error),
        LoadState::Ready(text) => dry_run_ready(text),
    }
}

fn dry_run_ready(preview: &str) -> Element<'_, UiAction> {
    container(
        column![
            caption("Dry-run preview"),
            container(scroll(
                text(preview)
                    .size(font::MONO)
                    .font(fonts::mono())
                    .line_height(1.5)
                    .style(theme::muted_text)
            ))
            .height(Length::Fit.max(160.0))
            .width(Fill)
            .padding(12)
            .style(theme::inset),
        ]
        .spacing(8),
    )
    .width(Fill)
    .boxed()
}
