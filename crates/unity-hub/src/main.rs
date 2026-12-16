// A GUI binary must not open a console window. Debug builds keep it so
// `cargo run` can show panics and backtraces.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod runtime;

use std::future::Future;

use runtime::Runtime;

/// iced's default executor creates one worker per CPU. All real work in this
/// app runs on the dedicated CLI reader or job threads, so two executor
/// threads are enough and keep the thread/stack footprint small.
struct SmallExecutor(futures::executor::ThreadPool);

impl iced::Executor for SmallExecutor {
    fn new() -> Result<Self, std::io::Error> {
        futures::executor::ThreadPoolBuilder::new()
            .pool_size(2)
            .create()
            .map(Self)
    }

    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        self.0.spawn_ok(future);
    }

    fn block_on<T>(&self, future: impl Future<Output = T>) -> T {
        self.0.block_on(future)
    }
}

/// iced picks the first adapter from `WGPU_BACKEND`, falling back to every
/// primary backend. On Windows that enumeration can land on Vulkan, which costs
/// roughly 60 MB more resident memory than DX12 for the same 2D scene. Prefer
/// the native backend unless the user has explicitly chosen one.
fn prefer_native_gpu_backend() {
    #[cfg(target_os = "windows")]
    if std::env::var_os("WGPU_BACKEND").is_none() {
        std::env::set_var("WGPU_BACKEND", "dx12");
    }
}

/// App id the Linux compositor matches against the installed desktop entry and
/// icon. Flatpak installs both under the manifest id.
#[cfg(any(target_os = "linux", test))]
fn linux_application_id_from(flatpak_id: Option<&str>) -> String {
    flatpak_id
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .unwrap_or("unity-rust-hub")
        .to_string()
}

#[cfg(target_os = "linux")]
fn linux_application_id() -> String {
    linux_application_id_from(std::env::var("FLATPAK_ID").ok().as_deref())
}

fn main() -> iced::Result {
    prefer_native_gpu_backend();

    let icon =
        iced::window::icon::from_rgba(include_bytes!("../assets/icon-128.rgba").to_vec(), 128, 128)
            .ok();

    #[cfg(target_os = "linux")]
    let platform_specific = iced::window::settings::PlatformSpecific {
        application_id: linux_application_id(),
        ..Default::default()
    };
    #[cfg(not(target_os = "linux"))]
    let platform_specific = Default::default();

    iced::application(Runtime::boot, Runtime::update, Runtime::view)
        .executor::<SmallExecutor>()
        .fonts(unity_hub_ui::fonts::ALL)
        .font(unity_hub_ui::fonts::SANS)
        .title("Unity Rust Hub")
        .theme(Runtime::theme)
        .subscription(Runtime::subscription)
        .window(iced::window::Settings {
            size: unity_hub_ui::WINDOW_SIZE,
            min_size: Some(unity_hub_ui::MIN_WINDOW_SIZE),
            icon,
            platform_specific,
            ..Default::default()
        })
        .centered()
        .run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatpak_id_uses_the_manifest_app_id() {
        assert_eq!(
            linux_application_id_from(Some("io.github.arreme.UnityRustHub")),
            "io.github.arreme.UnityRustHub"
        );
    }

    #[test]
    fn normal_linux_packaging_uses_the_desktop_slug() {
        assert_eq!(linux_application_id_from(None), "unity-rust-hub");
        assert_eq!(linux_application_id_from(Some("   ")), "unity-rust-hub");
    }
}
