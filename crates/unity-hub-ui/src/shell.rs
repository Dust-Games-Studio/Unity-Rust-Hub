use iced::widget::operation::Animation;
use iced::widget::scrollable::{AbsoluteOffset, Action, Scroll, Source, Viewport};
use iced::widget::Widget as _;
use iced::widget::{button, column, container, row, space, Id as WidgetId};
use iced::{Center, Element, Fill, Length, Padding};

use unity_hub_model::{
    CliConnectionVm, JobPhase, JobVm, NotificationActionState, NotificationVm, Page, ToastVm, Tone,
    UiAction, ViewModel,
};

use crate::components::{
    self, badge, count_badge, icon_tile, mono_wrapping, scroll, status_dot, ButtonKind,
};
use crate::fonts;
use crate::icons::{self, icon};
use crate::pages;
use crate::theme;
use crate::tokens::{font, spacing};
use crate::ui::{self, text};

const SIDEBAR_WIDTH: f32 = 228.0;
const RAIL_WIDTH: f32 = 320.0;

/// Sidebar plus a scrolling page, with the notification rail on the right when
/// it is open. Each page draws its own title, so there is no top bar.
///
/// The rail is a third column and the toast sits inline above the page, so
/// nothing is overlaid on the scrollable shell.
pub fn view(vm: &ViewModel) -> Element<'_, UiAction> {
    let mut content = column![].spacing(spacing::SECTION).width(Fill);

    content = content.push(pages::view(&vm.page));

    if let Some(job) = &vm.shell.job {
        content = content.push(job_view(job));
    }

    let body = column![scroll(content.boxed()).height(Fill).width(Fill).boxed()]
        .spacing(spacing::SECTION)
        .width(Fill)
        .height(Fill);

    let main = container(body)
        .width(Fill)
        .height(Fill)
        .padding(Padding {
            top: spacing::PAGE_TOP,
            right: spacing::PAGE_X,
            bottom: 48.0,
            left: spacing::PAGE_X,
        })
        .style(theme::page);

    let main: Element<'_, UiAction> = if let Some(toast) = &vm.shell.toast {
        let overlay =
            container(container(toast_view(toast)).width(Length::Fixed(ui::scaled_pixels(360.0))))
                .width(Fill)
                .height(Fill)
                .padding(Padding {
                    top: 0.0,
                    right: spacing::SECTION,
                    bottom: spacing::SECTION,
                    left: spacing::SECTION,
                })
                .align_x(iced::alignment::Horizontal::Right)
                .align_y(iced::alignment::Vertical::Bottom);

        iced::widget::stack![main.boxed(), overlay]
            .width(Fill)
            .height(Fill)
            .boxed()
    } else {
        main.boxed()
    };

    let mut root = row![sidebar(vm), vertical_line(), main]
        .height(Fill)
        .width(Fill);

    if vm.shell.rail_open {
        root = root.push(vertical_line()).push(rail(vm));
    }

    root.boxed()
}

fn vertical_line<'a>() -> Element<'a, UiAction> {
    container(space())
        .width(1)
        .height(Fill)
        .style(theme::vertical_line)
        .boxed()
}

fn sidebar(vm: &ViewModel) -> Element<'_, UiAction> {
    let brand = row![
        icon_tile(icons::BOX, Tone::Neutral, 36.0),
        column![
            text("Unity Rust Hub")
                .size(font::BODY_LARGE)
                .font(fonts::semibold()),
            text(concat!("v", env!("CARGO_PKG_VERSION")))
                .size(font::SMALL)
                .style(theme::faint_text),
        ]
        .spacing(1),
    ]
    .spacing(12)
    .align_y(Center);

    let nav_item = |page: Page| -> Element<'_, UiAction> {
        let active = vm.shell.page == page;

        let mut label = row![
            icon(page_icon(page), font::ICON),
            text(page_label(page))
                .size(font::BODY)
                .font(fonts::regular()),
        ]
        .spacing(12)
        .align_y(Center)
        .width(Fill);

        if page == Page::Toolchain && vm.shell.update_available {
            label = label
                .push(space().width(Fill).boxed())
                .push(status_dot(Tone::Warning));
        }

        button(label)
            .width(Fill)
            .padding([10.0, 12.0])
            .style(theme::nav_button(active))
            .on_press(UiAction::Navigate(page))
            .boxed()
    };

    let primary_nav = column(
        Page::ALL
            .iter()
            .filter(|page| **page != Page::Settings)
            .map(|page| nav_item(*page))
            .collect::<Vec<_>>(),
    )
    .spacing(4);

    let mut notifications_label = row![
        icon(icons::CIRCLE_DOT, font::ICON),
        text("Notifications")
            .size(font::BODY)
            .font(fonts::regular()),
        space().width(Fill),
    ]
    .spacing(12)
    .align_y(Center);

    if vm.shell.unread > 0 {
        notifications_label =
            notifications_label.push(count_badge(vm.shell.unread.to_string(), Tone::Danger));
    }

    let notifications_item = button(notifications_label)
        .width(Fill)
        .padding([10.0, 12.0])
        .style(theme::nav_button(vm.shell.rail_open))
        .on_press(UiAction::ToggleNotificationRail);

    let (tone, status, version): (Tone, &str, String) = match &vm.shell.cli {
        CliConnectionVm::Checking => (Tone::Neutral, "Checking CLI…", "—".to_string()),
        CliConnectionVm::Connected { version } => (
            Tone::Success,
            "CLI connected",
            version
                .clone()
                .unwrap_or_else(|| "unknown version".to_string()),
        ),
        CliConnectionVm::Missing => (Tone::Danger, "CLI missing", "not detected".to_string()),
    };

    let footer = container(
        row![
            status_dot(tone),
            column![
                text(status).size(font::SMALL).font(fonts::medium()),
                text(version)
                    .size(font::CAPTION)
                    .font(fonts::mono())
                    .style(theme::faint_text),
            ]
            .spacing(1),
        ]
        .spacing(10)
        .align_y(Center),
    )
    .padding([12.0, 14.0])
    .width(Fill)
    .style(theme::outline);

    container(
        column![
            container(brand).padding(Padding {
                top: 0.0,
                right: 8.0,
                bottom: 20.0,
                left: 8.0,
            }),
            primary_nav,
            space().height(Fill),
            notifications_item,
            nav_item(Page::Settings),
            space().height(8),
            footer,
        ]
        .spacing(4)
        .width(Fill)
        .height(Fill),
    )
    .width(SIDEBAR_WIDTH)
    .height(Fill)
    .padding([24.0, 16.0])
    .style(theme::sidebar)
    .boxed()
}

fn rail(vm: &ViewModel) -> Element<'_, UiAction> {
    let shell = &vm.shell;

    let mut header = row![
        text("Notifications")
            .size(font::CARD_TITLE)
            .font(fonts::semibold())
            .style(theme::primary_text),
        space().width(Fill),
    ]
    .spacing(spacing::SMALL)
    .align_y(Center);

    if shell.unread > 0 {
        header = header.push(count_badge(shell.unread.to_string(), Tone::Danger));
    }

    if !shell.notifications.is_empty() {
        header = header.push(
            components::button("Clear all", ButtonKind::Ghost)
                .on_press(UiAction::ClearNotifications)
                .padding(components::COMPACT)
                .boxed(),
        );
    }

    let body: Element<'_, UiAction> = if shell.notifications.is_empty() {
        components::empty(
            "No notifications.",
            "CLI advisories and app events appear here.",
        )
    } else {
        let mut list = column![].spacing(spacing::SMALL).width(Fill);

        for notification in &shell.notifications {
            list = list.push(notification_card(notification));
        }

        scroll(list.boxed()).height(Fill).width(Fill).boxed()
    };

    container(
        column![header, body]
            .spacing(spacing::CARD_GAP)
            .width(Fill)
            .height(Fill),
    )
    .width(RAIL_WIDTH)
    .height(Fill)
    .padding([spacing::SECTION, spacing::SECTION])
    .style(theme::sidebar)
    .boxed()
}

fn notification_card(notification: &NotificationVm) -> Element<'_, UiAction> {
    let tone = notification.tone;

    let header = row![
        icon(tone_glyph(tone), font::ICON_SMALL).style(theme::tone_text(tone)),
        container(mono_wrapping(notification.label.as_str())).width(Fill),
        components::action_tooltip(
            components::icon_only(icons::X, ButtonKind::Ghost).padding([2.0, 4.0]),
            "Dismiss notification",
            Some(UiAction::DismissNotification(notification.id)),
        ),
    ]
    .spacing(spacing::SMALL)
    .align_y(Center);

    let mut body = column![
        header,
        text(notification.message.as_str())
            .size(font::BODY)
            .width(Fill),
    ]
    .spacing(spacing::SMALL)
    .width(Fill);

    if let Some(command) = &notification.command {
        body = body.push(
            container(mono_wrapping(command.as_str()))
                .padding([spacing::SMALL, 10.0])
                .width(Fill)
                .style(theme::inset)
                .boxed(),
        );

        if let Some(actions) = notification_actions(notification) {
            body = body.push(actions);
        }
    }

    container(body)
        .padding(spacing::SMALL)
        .width(Fill)
        .style(theme::notice_card(tone))
        .boxed()
}

/// The action row for an entry that carries a command, or `None` when there is
/// nothing the user may do beyond the (absent) command itself.
fn notification_actions(notification: &NotificationVm) -> Option<Element<'_, UiAction>> {
    notification.command.as_ref()?;

    let mut actions = row![components::action_tooltip(
        components::icon_button(icons::COPY, "Copy", ButtonKind::Secondary)
            .padding(components::COMPACT),
        "Copy notification command",
        Some(UiAction::CopyNotificationCommand(notification.id)),
    ),]
    .spacing(spacing::SMALL)
    .align_y(Center);

    // The confirmation row replaces `run` under the primary one: three pills do
    // not fit the rail width at every text scale.
    let mut confirmation = row![].spacing(spacing::SMALL).align_y(Center);
    let mut confirming = false;

    match notification.state {
        NotificationActionState::Idle => {
            if notification.can_run {
                actions = actions.push(
                    components::button("Run", ButtonKind::Primary)
                        .on_press(UiAction::RunNotificationCommand(notification.id))
                        .padding(components::COMPACT)
                        .boxed(),
                );
            }
        }
        NotificationActionState::Confirming => {
            actions = actions.push(
                text("Run this command?")
                    .size(font::SMALL)
                    .style(theme::muted_text)
                    .width(Fill)
                    .boxed(),
            );
            confirmation = confirmation
                .push(
                    components::button("Confirm", ButtonKind::Primary)
                        .on_press(UiAction::ConfirmNotificationCommand(notification.id))
                        .padding(components::COMPACT)
                        .boxed(),
                )
                .push(
                    components::button("Cancel", ButtonKind::Secondary)
                        .on_press(UiAction::CancelNotificationCommand(notification.id))
                        .padding(components::COMPACT)
                        .boxed(),
                );
            confirming = true;
        }
        NotificationActionState::Running => {
            actions = actions.push(components::loading("Running…"));
        }
        NotificationActionState::Failed => {
            actions = actions.push(badge("Failed", Tone::Danger));

            if notification.can_run {
                actions = actions.push(
                    components::button("Run", ButtonKind::Primary)
                        .on_press(UiAction::RunNotificationCommand(notification.id))
                        .padding(components::COMPACT)
                        .boxed(),
                );
            }
        }
    }

    let mut buttons = column![actions].spacing(spacing::SMALL).width(Fill);

    if confirming {
        buttons = buttons.push(confirmation.boxed());
    }

    Some(buttons.boxed())
}

fn toast_view(toast: &ToastVm) -> Element<'_, UiAction> {
    components::notice(
        toast.tone,
        tone_glyph(toast.tone),
        row![
            text(toast.message.as_str()).size(font::BODY).width(Fill),
            components::action_tooltip(
                components::icon_only(icons::X, ButtonKind::Ghost).padding([2.0, 4.0]),
                "Dismiss toast",
                Some(UiAction::DismissToast(toast.id)),
            ),
        ]
        .spacing(spacing::SMALL)
        .align_y(iced::Alignment::Start)
        .boxed(),
    )
}

/// The glyph a tone uses in the rail and the toast.
fn tone_glyph(tone: Tone) -> char {
    match tone {
        Tone::Success => icons::CIRCLE_CHECK,
        Tone::Warning => icons::TRIANGLE_ALERT,
        Tone::Danger => icons::CIRCLE_ALERT,
        _ => icons::INFO,
    }
}

/// Distance in logical pixels within which the log viewport counts as being
/// at the bottom. Matches the snap tolerance of the scroll operations.
const LOG_FOLLOW_EPSILON: f32 = 1.0;

/// Whether a job log scroll notification should keep the view pinned to the
/// end. Following only applies to a running job: a finished, failed, or
/// cancelled job leaves the user's scroll position alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LogFollow {
    Stay,
    JumpToEnd,
}

fn log_follow(scroll: &Scroll, running: bool) -> LogFollow {
    if !running {
        return LogFollow::Stay;
    }

    let viewport = scroll.viewport;

    // A log that fits in its inset is not scrollable, so there is nothing to
    // follow and no notification to move.
    if viewport.content.height <= viewport.bounds.height {
        return LogFollow::Stay;
    }

    let at_bottom = |viewport: Viewport| viewport.distance_to_end().y <= LOG_FOLLOW_EPSILON;

    match scroll.source {
        // New output (or a resize) keeps the view pinned only if it was
        // already at the bottom. The first layout has no origin: a running job
        // that opens with more lines than fit starts following from the end.
        Source::Content | Source::Resize => {
            if scroll.origin.is_none_or(at_bottom) {
                LogFollow::JumpToEnd
            } else {
                LogFollow::Stay
            }
        }
        // Scrolling away suspends following; returning to the bottom resumes
        // it by pinning the exact end offset instead of a relative position,
        // so a later job finish cannot drag the view along with new lines.
        Source::Wheel | Source::Touch | Source::Scrollbar | Source::AutoScroll => {
            if at_bottom(viewport) {
                LogFollow::JumpToEnd
            } else {
                LogFollow::Stay
            }
        }
        Source::Operation | Source::Action => LogFollow::Stay,
    }
}

fn log_scroll_action(scroll: Scroll, running: bool) -> Action<UiAction> {
    if log_follow(&scroll, running) != LogFollow::JumpToEnd {
        return Action::None;
    }

    let viewport = scroll.viewport;
    let bottom = (viewport.content.height - viewport.bounds.height).max(0.0);

    Action::ScrollTo(
        AbsoluteOffset {
            x: None,
            y: Some(bottom),
        },
        Animation::Instant,
    )
}

fn job_log_scroll(job: &JobVm, scroll: Scroll) -> Action<UiAction> {
    log_scroll_action(scroll, job.phase == JobPhase::Running)
}

fn job_view(job: &JobVm) -> Element<'_, UiAction> {
    let (tone, glyph) = match job.phase {
        JobPhase::Succeeded => (Tone::Success, icons::CIRCLE_CHECK),
        JobPhase::Failed => (Tone::Danger, icons::CIRCLE_X),
        JobPhase::Cancelled => (Tone::Warning, icons::BAN),
        JobPhase::Running => (Tone::Neutral, icons::LOADER),
    };
    let running = job.phase == JobPhase::Running;

    let action: Element<'_, UiAction> = if running {
        components::button("Cancel", ButtonKind::Danger)
            .on_press(UiAction::CancelJob)
            .padding(components::COMPACT)
            .boxed()
    } else {
        components::button("Dismiss", ButtonKind::Secondary)
            .on_press(UiAction::DismissJob)
            .padding(components::COMPACT)
            .boxed()
    };

    let header = row![
        icon_tile(glyph, tone, 40.0),
        column![
            text(job.kind.as_str())
                .size(font::CARD_TITLE)
                .font(fonts::semibold())
                .style(theme::primary_text),
            row![
                text(job.command.as_str())
                    .size(font::MONO)
                    .font(fonts::mono())
                    .style(theme::faint_text)
                    .width(Fill),
                components::action_tooltip(
                    components::icon_button(icons::COPY, "Copy", ButtonKind::Ghost)
                        .padding([2.0, 6.0]),
                    "Copy command",
                    Some(UiAction::CopyText(job.command.clone())),
                ),
            ]
            .spacing(6)
            .align_y(Center)
            .width(Fill),
        ]
        .spacing(2)
        .width(Fill),
        badge(job_phase_label(job.phase), tone),
        action,
    ]
    .spacing(14)
    .align_y(Center);

    let mut details = column![header].spacing(16);

    if running {
        details = details.push(
            row![
                iced::widget::progress_bar(0.0..=100.0, job.progress)
                    .length(Fill)
                    .girth(6.0)
                    .style(theme::progress_bar),
                text(format!("{:.0}%", job.progress))
                    .size(font::SMALL)
                    .font(fonts::mono())
                    .style(theme::muted_text),
            ]
            .spacing(12)
            .align_y(Center)
            .boxed(),
        );
    }

    if let Some(message) = &job.message {
        details = details.push(
            text(message.as_str())
                .size(font::BODY)
                .style(theme::muted_text)
                .boxed(),
        );
    }

    if let Some(error) = &job.error {
        details = details.push(components::error_text(error));
    }

    // Keep the log block at a fixed child index across phases. iced diffs
    // widget trees positionally, so conditionally adding the progress,
    // message, or error rows before the log would shift its slot and discard
    // the scrollable state (snapping the viewport to the top). The details
    // column absorbs those conditional rows, and an empty placeholder keeps
    // the log's own slot stable even before the first log line arrives.
    let log: Element<'_, UiAction> = if job.logs.is_empty() {
        space().height(0).boxed()
    } else {
        column![
            row![
                components::caption("Log"),
                space().width(Fill),
                components::action_tooltip(
                    components::icon_button(icons::COPY, "Copy log", ButtonKind::Secondary)
                        .padding(components::COMPACT),
                    "Copy log",
                    Some(UiAction::CopyText(job.logs.to_string())),
                ),
            ]
            .spacing(12)
            .align_y(Center),
            container(
                scroll(
                    text(job.logs.as_ref())
                        .size(font::MONO)
                        .font(fonts::mono())
                        .line_height(1.55)
                        .style(theme::muted_text),
                )
                .id(job_log_id(job))
                .height(160)
                .on_scroll(move |scroll| job_log_scroll(job, scroll)),
            )
            .padding([12.0, 14.0])
            .width(Fill)
            .style(theme::inset),
        ]
        .spacing(8)
        .boxed()
    };

    let body = column![details, log].spacing(16);

    container(body)
        .padding(spacing::CARD)
        .width(Fill)
        .style(theme::card)
        .boxed()
}

/// The log scrollable is keyed to its job. iced resets a scrollable's state
/// when its id changes, so replacing the active job with a new one starts the
/// log at the top with fresh follow state instead of inheriting the previous
/// job's scroll offset.
fn job_log_id(job: &JobVm) -> WidgetId {
    WidgetId::from(format!("job-log-{}", job.id))
}

fn job_phase_label(phase: JobPhase) -> &'static str {
    match phase {
        JobPhase::Running => "running",
        JobPhase::Succeeded => "succeeded",
        JobPhase::Failed => "failed",
        JobPhase::Cancelled => "cancelled",
    }
}

fn page_icon(page: Page) -> char {
    match page {
        Page::Overview => icons::DASHBOARD,
        Page::Toolchain => icons::TERMINAL,
        Page::Editors => icons::BOX,
        Page::Projects => icons::FOLDERS,
        Page::Templates => icons::PACKAGE,
        Page::Processes => icons::CPU,
        Page::Skills => icons::SPARKLES,
        Page::Diagnostics => icons::WRENCH,
        Page::Changelog => icons::NEWSPAPER,
        Page::Settings => icons::SETTINGS,
    }
}

pub fn page_label(page: Page) -> &'static str {
    match page {
        Page::Overview => "Overview",
        Page::Toolchain => "Toolchain",
        Page::Editors => "Editors",
        Page::Projects => "Projects",
        Page::Templates => "Templates",
        Page::Processes => "Processes",
        Page::Skills => "Skills",
        Page::Diagnostics => "Diagnostics",
        Page::Changelog => "Changelog",
        Page::Settings => "Settings",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::widget::{tree, Tree};
    use iced::widget::scrollable::Offset;
    use iced::{Rectangle, Size};
    use unity_hub_model::UiError;

    const VIEWPORT_HEIGHT: f32 = 160.0;

    fn viewport(content_height: f32, offset_y: f32) -> Viewport {
        Viewport {
            x: Offset::Absolute(0.0),
            y: Offset::Absolute(offset_y),
            bounds: Rectangle {
                x: 0.0,
                y: 0.0,
                width: 300.0,
                height: VIEWPORT_HEIGHT,
            },
            content: Size::new(300.0, content_height),
        }
    }

    fn scroll(source: Source, origin: Option<Viewport>, viewport: Viewport) -> Scroll {
        Scroll {
            viewport,
            origin,
            source,
            target: None,
        }
    }

    fn assert_jump_to_end(scroll: Scroll, running: bool, expected_y: f32) {
        assert_eq!(log_follow(&scroll, running), LogFollow::JumpToEnd);

        match log_scroll_action(scroll, running) {
            Action::ScrollTo(AbsoluteOffset { x, y }, Animation::Instant) => {
                assert_eq!(x, None);
                assert_eq!(y, Some(expected_y));
            }
            other => panic!("expected an immediate scroll to the end, got {other:?}"),
        }
    }

    fn assert_stay(scroll: Scroll, running: bool) {
        assert_eq!(log_follow(&scroll, running), LogFollow::Stay);
        assert!(matches!(log_scroll_action(scroll, running), Action::None));
    }

    #[test]
    fn running_log_follows_new_output_from_the_bottom() {
        // The old viewport ended at 500 - 160 = 340; new output grows the log
        // to 600 while the absolute offset stays put.
        let scroll = scroll(
            Source::Content,
            Some(viewport(500.0, 340.0)),
            viewport(600.0, 340.0),
        );

        assert_jump_to_end(scroll, true, 440.0);
    }

    #[test]
    fn running_log_with_an_unknown_origin_starts_at_the_end() {
        let scroll = scroll(Source::Content, None, viewport(600.0, 0.0));

        assert_jump_to_end(scroll, true, 440.0);
    }

    #[test]
    fn scrolling_up_suspends_following_and_returning_to_the_bottom_resumes() {
        let scrolled_up = scroll(
            Source::Wheel,
            Some(viewport(600.0, 440.0)),
            viewport(600.0, 200.0),
        );
        assert_stay(scrolled_up, true);

        // New output while scrolled up leaves the view where it was.
        let new_output = scroll(
            Source::Content,
            Some(viewport(600.0, 200.0)),
            viewport(700.0, 200.0),
        );
        assert_stay(new_output, true);

        // Returning to the bottom resumes following on the next output.
        let back_at_bottom = scroll(
            Source::Wheel,
            Some(viewport(700.0, 200.0)),
            viewport(700.0, 540.0),
        );
        assert_jump_to_end(back_at_bottom, true, 540.0);
    }

    #[test]
    fn finished_job_never_yanks_the_view() {
        // The job finishes while its log grows: even from the old bottom the
        // absolute offset stays where it was.
        let content_growth = scroll(
            Source::Content,
            Some(viewport(500.0, 340.0)),
            viewport(600.0, 340.0),
        );
        assert_stay(content_growth, false);

        let resize = scroll(
            Source::Resize,
            Some(viewport(600.0, 440.0)),
            viewport(600.0, 440.0),
        );
        assert_stay(resize, false);

        let user_scrolls_to_bottom = scroll(
            Source::Wheel,
            Some(viewport(600.0, 100.0)),
            viewport(600.0, 440.0),
        );
        assert_stay(user_scrolls_to_bottom, false);
    }

    #[test]
    fn short_log_is_unaffected() {
        // A log shorter than the inset produces no scroll range and no jump.
        let scroll = scroll(
            Source::Content,
            Some(viewport(80.0, 0.0)),
            viewport(100.0, 0.0),
        );

        assert_stay(scroll, true);
    }

    fn log_job(id: &str) -> JobVm {
        JobVm {
            id: id.to_string(),
            kind: "editor-install".to_string(),
            command: "unity install lts --yes --format ndjson".to_string(),
            phase: JobPhase::Running,
            progress: 0.0,
            message: None,
            error: None,
            logs: "line\n".into(),
        }
    }

    #[test]
    fn each_job_gets_its_own_log_scrollable_identity() {
        // iced resets a scrollable's state when its id changes in `diff`, so
        // a new job's log cannot inherit the previous job's scroll offset.
        let first = log_job("job-1-0");
        let second = log_job("job-2-1");
        assert_ne!(job_log_id(&first), job_log_id(&second));

        // Updates to the same job keep the same identity, so its offset and
        // follow state survive progress and log refreshes.
        let same_job = log_job("job-1-0");
        assert_eq!(job_log_id(&first), job_log_id(&same_job));
    }

    #[test]
    fn job_scroll_wiring_follows_only_while_the_phase_is_running() {
        let at_bottom = || {
            scroll(
                Source::Content,
                Some(viewport(500.0, 340.0)),
                viewport(600.0, 340.0),
            )
        };

        let running = log_job("job-wiring");
        assert!(matches!(
            job_log_scroll(&running, at_bottom()),
            Action::ScrollTo(..)
        ));

        for phase in [JobPhase::Succeeded, JobPhase::Failed, JobPhase::Cancelled] {
            let mut job = log_job("job-wiring");
            job.phase = phase;
            assert!(
                matches!(job_log_scroll(&job, at_bottom()), Action::None),
                "{phase:?} should not follow the log"
            );
        }
    }

    fn state_ptr(tree: &Tree) -> *const dyn std::any::Any {
        match &tree.state {
            tree::State::Some(state) => &**state,
            tree::State::None => panic!("expected a stateful widget"),
        }
    }

    #[test]
    fn job_log_tree_slot_survives_phase_changes() {
        // iced reconciles children positionally. Keep the log block at a
        // stable body index and prove its scrollable tree state survives the
        // Running -> finished/failed/cancelled transitions.
        let running_job = log_job("job-phase");
        let mut running_view = job_view(&running_job);
        let mut tree = Tree::new(&running_view);
        tree.diff(&mut running_view);

        let probe = crate::components::scroll(text("probe"));
        let scrollable_tag = Tree::new(&probe).tag;

        let body = &tree.children[0];
        assert_eq!(
            body.children.len(),
            2,
            "job body keeps fixed details and log slots"
        );
        assert_eq!(
            body.children[0].children.len(),
            2,
            "running details show the header and progress row"
        );
        let log = &body.children[1];
        assert_eq!(
            log.children.len(),
            2,
            "the log slot holds the header and inset container"
        );
        let scrollable = &log.children[1].children[0];
        assert_eq!(scrollable.tag, scrollable_tag);
        let saved_state = state_ptr(scrollable);

        let mut succeeded = log_job("job-phase");
        succeeded.phase = JobPhase::Succeeded;
        succeeded.message = Some("Installed.".to_string());

        let mut cancelled = log_job("job-phase");
        cancelled.phase = JobPhase::Cancelled;

        let mut failed = log_job("job-phase");
        failed.phase = JobPhase::Failed;
        failed.message = Some("Upgrading project…".to_string());
        failed.error = Some(UiError {
            code: "NETWORK_UNREACHABLE".to_string(),
            message: "Project upgrade failed.".to_string(),
            detail: None,
            action: None,
        });

        for (job, detail_count) in [(succeeded, 2usize), (cancelled, 1usize), (failed, 3usize)] {
            let mut next_view = job_view(&job);
            tree.diff(&mut next_view);

            let body = &tree.children[0];
            assert_eq!(
                body.children.len(),
                2,
                "{:?} keeps fixed details and log slots",
                job.phase
            );
            assert_eq!(
                body.children[0].children.len(),
                detail_count,
                "{:?} details render the expected conditional rows",
                job.phase
            );
            let log = &body.children[1];
            assert_eq!(
                log.children.len(),
                2,
                "{:?} keeps the log block structure",
                job.phase
            );
            let scrollable = &log.children[1].children[0];
            assert_eq!(scrollable.tag, scrollable_tag);
            assert!(
                std::ptr::eq(state_ptr(scrollable), saved_state),
                "{:?} replaced the log scrollable state",
                job.phase
            );
        }
    }

    #[test]
    fn toast_is_overlaid_not_inserted_above_the_page() {
        let fixtures = crate::fixtures::all();
        let no_toast = fixtures
            .iter()
            .find(|fixture| fixture.name == "Overview")
            .expect("base fixture")
            .view_model
            .clone();
        let toast = fixtures
            .iter()
            .find(|fixture| fixture.name == "Notifications · toast")
            .expect("toast fixture")
            .view_model
            .clone();

        fn root_tree(vm: &ViewModel) -> Tree {
            let mut view = view(vm);
            let mut tree = Tree::new(&view);
            tree.diff(&mut view);
            tree
        }

        let without = root_tree(&no_toast);
        let with = root_tree(&toast);
        assert_eq!(without.children.len(), with.children.len());
        assert_ne!(
            without.children[2].tag, with.children[2].tag,
            "a toast must wrap the main area in an overlay stack"
        );
        assert_eq!(with.children[2].children.len(), 2);
        let base_main = &with.children[2].children[0];
        assert_eq!(
            base_main.children[0].children.len(),
            1,
            "the body must keep only the scrolling content, with no inline toast row"
        );
    }
}
