use crate::{
    DiagnoseTopic, DocsScopeVm, ErrorActionVm, NewProjectField, Page, SkillScopeVm,
    TemplateAuthoringMode, TemplateField, TemplateKindFilter, ToolId, UpgradeCloudChoice,
};

/// Everything a screen is allowed to ask the application to do.
///
/// Actions carry stable identifiers (an Editor version, a module id, a project
/// path) rather than indices into a snapshot, so a refresh between a click and
/// its handling cannot target the wrong row. Async results and job lifecycle
/// events stay inside the controller.
#[derive(Debug, Clone)]
pub enum UiAction {
    Navigate(Page),
    Refresh,
    /// Runs the primary action shown on a failed read or job. The controller
    /// resolves the target itself; the UI never retries by holding a closure.
    RunErrorAction(ErrorActionVm),
    /// Copies the combined diagnostics report (doctor + env + proxy) as plain
    /// text. Reads only; nothing on that page mutates the machine.
    CopyDiagnosticsReport,
    /// Runs `unity doctor` on demand. It is deliberately not part of the
    /// automatic Diagnostics load because its credential probe can trigger a
    /// polkit password prompt.
    LoadDoctor,
    /// Copies one redacted `unity diagnose` report.
    CopyDiagnoseReport(DiagnoseTopic),
    DismissJob,
    CancelJob,

    // Toolchain
    /// Re-reads every tool card on the Toolchain page.
    RefreshToolchain,
    /// Re-runs one tool's sign-in and update check. The other cards and the
    /// release-notes cache are untouched; a tool the identity read reported
    /// missing is a no-op, because it has no network answer.
    RetryToolNetwork(ToolId),
    /// Opens the update review for one tool, loading its release notes.
    ReviewToolUpdate(ToolId),
    /// Applies the reviewed update as a streamed job.
    ApplyToolUpdate(ToolId),
    /// Copies the exact copy-only update command for one tool.
    CopyToolUpdateCommand(ToolId),
    /// Closes the tool update review dialog.
    CloseToolUpdate,

    // Notification centre
    ToggleNotificationRail,
    DismissNotification(u64),
    ClearNotifications,
    DismissToast(u64),
    CopyNotificationCommand(u64),
    RunNotificationCommand(u64),
    ConfirmNotificationCommand(u64),
    CancelNotificationCommand(u64),

    SignIn,
    TextScaleChanged(u16),
    FontFamilyChanged(String),
    OpenInstallCli,
    CliChannelChanged(String),
    CliConsentToggled(bool),
    InstallCli,
    UpdateCli,
    CliUpdateChannelChanged(String),
    CliUpdateTargetChanged(String),
    LoadCliUpdateChangelog,
    PreviewCliUpdate,
    /// Applies the update after the target changelog was shown.
    StartCliUpdate,
    /// Opens the confirmed `--rollback` dialog.
    OpenCliRollback,
    CliRollbackVersionChanged(String),
    CliRollbackConfirmed(bool),
    StartCliRollback,
    InstallVersionChanged(String),
    /// Selects the build to install. `None` is the host default and is left
    /// out of the command.
    InstallArchitectureChanged(Option<String>),
    LoadModules,
    ToggleModule(String, bool),
    SelectAllModules(bool),
    HeadlessToggled(bool),
    AcceptEulaToggled(bool),
    PreviewInstall,
    StartInstallEditor,
    /// Expands or collapses the install card's Advanced area.
    InstallAdvancedToggled(bool),
    InstallResumeToggled(bool),
    InstallDownloadOnlyToggled(bool),
    InstallNoWaitToggled(bool),
    InstallTimeoutChanged(String),
    InstallSetDefaultToggled(bool),
    InstallRetriesChanged(String),
    /// Re-runs the interrupted install with `--resume`, reusing its cache.
    ResumeInstallEditor,
    /// `install-modules --retries`.
    DialogRetriesChanged(String),
    /// `install-modules -d/--download-directory`.
    DialogDownloadDirectoryChanged(String),
    UseRelease(String, String),
    /// Version and architecture identify one installed build, because the CLI
    /// can have an `arm64` and an `x86_64` Editor of the same version.
    OpenEditorModules(String, String),
    /// Stores this build as the default Editor. The architecture is required
    /// so a two-build version is never resolved by guesswork.
    SetDefaultEditor(String, String),
    /// Clears the stored default Editor.
    ClearDefaultEditor,
    /// Opens the prune review dialog and starts the report-only scan.
    OpenPrune,
    /// Re-runs `unity editors prune --remove-missing` (still removes nothing).
    PruneScan,
    /// The user's explicit confirmation for deleting the unused candidates.
    PruneConfirmed(bool),
    /// The user's explicit confirmation for dropping missing registry entries.
    PruneMissingConfirmed(bool),
    /// Opts into `--force` after a failed running-Editor check.
    PruneForceToggled(bool),
    /// Runs the streamed `--remove` job. Ignored without `PruneConfirmed(true)`.
    StartPruneRemove,
    /// Runs the streamed `--remove-missing` job. Changes the registry only.
    StartPruneRemoveMissing,
    /// Opens the verify dialog and reads one build's structural check.
    OpenVerify(String, String),
    /// Expands or collapses the raw log of a failed verify.
    ToggleVerifyRaw,
    CloseModal,
    ToggleDialogModule(String, bool),
    DialogEulaToggled(bool),
    StartInstallModules,
    ProjectSearchChanged(String),
    AddProject,
    OpenProjectRemove(String),
    ConfirmProjectRemove,
    ToggleProjectFavorite(String, bool),
    OpenProject(String),
    OpenProjectUpgrade(String),
    UpgradeTargetChanged(String),
    UpgradeCloudChoiceChanged(UpgradeCloudChoice),
    UpgradeCloudProjectChanged(String),
    UpgradeConfirmed(bool),
    StartUpgrade,
    /// Types the GitHub repository the new skill is installed from.
    SkillRepositoryChanged(String),
    /// Types the optional skill name or path.
    SkillNameChanged(String),
    /// Types the optional version or git ref to pin.
    SkillVersionChanged(String),
    /// Types the optional target agent id.
    SkillAgentChanged(String),
    /// Picks project or user scope.
    SkillScopeChanged(SkillScopeVm),
    /// Installs every skill in the repository (`--all`).
    SkillAllToggled(bool),
    /// Replaces existing copies (`--force`).
    SkillForceToggled(bool),
    /// Runs `gh skill install` with the form's validated options.
    InstallSkillFromRepo,
    /// Runs `gh skill update --all --dry-run`.
    PreviewSkillUpdate,
    /// Runs `gh skill update --all`.
    UpdateSkills,
    /// Selects a registered project or folder path to inspect project skills.
    SkillProjectSelected(String),
    /// Opens the folder picker to choose a project or Git repository.
    ChooseSkillProjectFolder,
    /// Opens the migrate/install-to-agent dialog for an installed skill row.
    OpenSkillMigration {
        scope: SkillScopeVm,
        path: String,
        migrate_to_agents: bool,
    },
    /// Closes the migration dialog without removing anything.
    CloseSkillMigration,
    /// Picks the target agent for a skill migration.
    SkillMigrationAgentChanged(String),
    /// Picks the target scope for a skill migration.
    SkillMigrationScopeChanged(SkillScopeVm),
    /// Replaces existing copies at the target (`--force`).
    SkillMigrationForceToggled(bool),
    /// Starts the `gh skill install` migration job.
    ApplySkillMigration,
    /// Confirms removal of the old skill copy after a successful migration.
    ConfirmSkillRemoval,
    /// Keeps the old skill copy and closes the removal confirmation.
    KeepSkillRemoval,
    ChangelogTargetChanged(String),
    LoadChangelog,
    ToggleRawChangelog,
    /// Filters the release notes to entries touching this app's CLI surface.
    ToggleChangelogImpact(bool),
    /// Changes the advanced docs collection for entry lookups.
    ChangelogDocsScopeChanged(DocsScopeVm),
    /// Types the package name used by the package docs scope.
    ChangelogDocsPackageChanged(String),
    /// Resolves one entry's docs topic with `unity docs --url`.
    LookupChangelogDocs {
        topic: String,
        scope: DocsScopeVm,
    },
    /// Hands a resolved docs URL to the OS opener. The UI only emits this on
    /// a click; the app never launches a browser from a lookup.
    OpenExternalUrl(String),
    CliPathChanged(String),
    SaveCliPath,
    ClearCliPath,

    // Templates
    TemplatesEditorChanged(String),
    TemplateFilterChanged(TemplateKindFilter),
    TemplateInstalledOnlyToggled(bool),
    OpenTemplateDetail(String),
    OpenTemplateAuthoring(TemplateAuthoringMode),
    TemplateAuthoringProjectChanged(String),
    TemplateFieldChanged(TemplateField, String),
    TemplateOverwriteToggled(bool),
    StartTemplateAuthoring,

    // New Project wizard
    OpenNewProject,
    NewProjectFieldChanged(NewProjectField, String),
    NewProjectBrowseParent,
    NewProjectEditorChanged(String),
    NewProjectArchitectureChanged(String),
    NewProjectTemplateChanged(String),
    NewProjectBuiltinToggled(bool),
    NewProjectOpenToggled(bool),
    NewProjectNext,
    NewProjectBack,
    StartNewProject,

    // Processes
    RefreshProcesses,
    ProcessMetricsToggled(bool),
    CopyText(String),
    OpenFolder(String),
}
