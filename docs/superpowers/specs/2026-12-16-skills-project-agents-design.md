# Skills: per-project views, agent migration, and `.agents` recommendation — design

Date: 2026-12-16
Status: proposed (awaiting approval)

## Intent

Improve the Skills screen's integration with `gh skill`:

1. Let the user inspect skills for a **specific project**, not only the Git
   repository the Hub was launched from.
2. Show **User skills** and **Project skills** as separate views with independent
   state.
3. Let the user migrate or install an existing skill to another agent host
   and/or scope.
4. Recommend moving agent-specific skills (for example
   `~/.config/opencode/skills`) into the cross-agent `.agents/skills` folder
   (`~/.agents/skills` for User scope, `<project>/.agents/skills` for Project
   scope).

User decisions already made:

- Project selection: registered Projects list **plus** a Choose folder picker,
  defaulting to the detected Git/cwd project when available. The selection is
  initialized once at boot (or first Skills entry) and then persists for the
  session across navigation, Refresh, and job-completion reloads until the user
  explicitly picks another project.
- Separation: two stacked cards (User skills, Project skills).
- Move behaviour: install into the target first, then ask for explicit
  confirmation before removing the old copy (never delete automatically).
- Approach A: independent scoped `gh skill list` reads plus in-app migration.

## Goals

- User card reads `gh skill list --scope user`; Project card reads
  `gh skill list --scope project` with `cwd` at the selected project's Git root.
- Project picker offers registered Hub projects and a folder picker. A selected
  folder inside a Git repo resolves to that repo's root; a folder outside Git
  shows a clear "not a Git repository" note instead of a failed read.
- Both cards have independent loading/error/retry/empty states and warnings.
- Install form uses a picker of `gh`'s supported agent ids, defaulting to
  `universal` (`.agents` cross-agent placement), and installs Project-scope
  skills into the selected project's Git root.
- Each skill row distinguishes cross-agent `.agents` placement from
  agent-specific placement. Agent-specific rows show a recommendation and a
  **Migrate to `.agents`** action; every row can open an **Install to
  agent…** dialog for another target agent/scope.
- Migration runs `gh skill install` as a job with exact command preview. On
  success, if the destination is a different directory, the app opens an
  explicit confirmation to remove the old copy. Source deletion is guarded by
  path/skill-directory checks and runs only on confirm.
- User and Project export blocks remain copyable and separate.
- Existing `gh skill` token validation, job card logs, no-gh actionable errors,
  and design-token/component rules stay intact.

## Non-goals

- Running arbitrary shell commands; all `gh` calls remain `CommandSpec` argv.
- Managing skills from non-GitHub remote providers.
- Automatically deleting old skill directories without a confirmation.
- Editing `SKILL.md` contents or resolving merge conflicts in skill files.
- Pulling skill content from the GitHub API directly; `gh skill` stays the
  source of truth.
- Supporting `gh` versions without the preview `gh skill` commands.

## Constraints

- Layer rules (`AGENTS.md`): `unity-core` builds/parses commands and owns
  validators; `unity-hub-model` is pure VMs/actions; controller maps state and
  owns jobs/filesystem effects; UI renders components only.
- `gh skill install --agent universal --scope user|project` writes
  `~/.agents/skills/<skill>` or `<git-root>/.agents/skills/<skill>` (verified
  with gh 2.107). `gh skill list --scope project` resolves the project scope
  from the process cwd's Git root; outside a Git repo it returns `[]`.
- `gh skill install --from-local <skill-dir> <skill> --agent ... --scope ...`
  can copy an agent-specific skill directory into another host/scope.
- `gh skill` has no uninstall command, so removal is an app filesystem action
  requiring explicit confirmation and safety validation.
- `gh skill list --json` output is untrusted data: paths/tokens used in argv or
  deletion must be validated; display and export never invent tokens.
- Existing fixtures and docs are part of the feature; update
  `docs/design/contract.md` and README.

## Approaches considered

- **A. Independent scoped reads + in-app migration (chosen).** Separate User
  and Project `LoadState`s; project selection state with registered options and
  folder picker; agent picker; migration modal/job and guarded removal
  confirmation. Trades: more model/controller state and one new modal, buys:
  independent error handling, real project scope, real migration flow.
- **B. One combined `gh skill list` split by rows.** Smaller controller, but
  the user read becomes coupled to the selected project's cwd and one read
  failure hides both scopes; rejected for separate-view requirement.
- **C. Copy-paste command helper only.** No in-app migration/removal; rejected
  because the user wants in-app installing/migrating and confirmed removal.

## Design

### Core (`unity-core::toolchain::gh_skill`)

- Extend the list read to accept a scope:
  `list(cli: &ToolCli, scope: Option<GhSkillScope>, cwd: Option<&Path>)` (or
  `list_scoped` + existing wrapper). When scope is `Some`, add `--scope
  user|project` to `gh skill list --json ...`; Project commands receive the
  selected Git root as `cwd`.
- Add a supported-agent table (`GH_SKILL_AGENTS` / `supported_agents()`)
  matching `gh skill install --help` values (including `universal` and dotted
  ids such as `antigravity2.0`), with `universal` first/recommended in the
  controller/UI. Validators keep accepting `[a-z0-9.-]+` agent slugs.
- Add migration command construction:
  - `GhSkillMigrationSource::Repository { repository, skill, version, pinned }`
    builds `gh skill install <repo> <skill>[ @version | --pin version ]
    --agent <agent> --scope <scope> [--force]`.
  - `GhSkillMigrationSource::LocalDirectory { path, skill }` builds
    `gh skill install <path> <skill> --from-local --agent <agent> --scope
    <scope> [--force]`; validate path is an existing directory containing
    `SKILL.md`, and validate skill/agent/scope tokens.
  - `migration_args`/`migration_spec(cli, options, cwd)` with the same gh env
    (`GH_PROMPT_DISABLED`, `GH_NO_UPDATE_NOTIFIER`) and `cwd` = target Git root
    for Project scope, or user home when available for User scope.
- Keep `gh skill` missing error detail; expose `is_agents_folder_path(path)`
  helper (pure) or equivalent in controller for cross-agent detection.

### Model (`unity-hub-model`)

- `SkillsVm` becomes:
  - `user_skills: LoadState<Vec<SkillRowVm>>`
  - `project_skills: LoadState<Vec<SkillRowVm>>`
  - `project: SkillProjectVm`
  - `install: SkillInstallFormVm`
  - `update_command`, `update_dry_run_command`, `update_cwd_note: Option<String>`,
    `job_running`
  - `user_export: SkillExportVm`, `project_export: SkillExportVm`
- `SkillProjectVm`:
  - `options: Vec<SkillProjectOptionVm { path, label, git_root, registered }>`
  - `selected_path: Option<String>`, `selected_label: Option<String>`,
    `git_root: Option<String>`
  - `note: Option<String>` (e.g. "Selected folder is not inside a Git
    repository; project-scope skills require a Git repository.")
- `SkillRowVm` gains:
  - `scope_kind: SkillScopeVm`
  - `cross_agent: bool` (true only when path is under `.agents/skills`)
  - `migration_hint: Option<String>` (recommend `.agents/skills` with
    scope-specific wording)
- `SkillInstallFormVm` gains `agent_options: Vec<String>` (supported gh agents,
  `universal` first; default agent is `universal`) and keeps existing
  validation/command fields; Project scope availability now comes from the
  selected project's Git root, not the Hub's launch cwd.
- `ModalVm::SkillMigration(Box<SkillMigrationVm>)`:
  - `source_name`, `source_path`, `source_scope`, `source_agents`,
    `github_backed`, `repository`, `version`, `pinned`
  - `agent`, `agent_options` (default `universal`; prefilled by Migrate to
    `.agents` or Install to agent)
  - `scope: SkillScopeVm`, `project_scope_available`, `project_scope_path`,
    `project_scope_note`
  - `force: bool`, `command: String`, `can_apply: bool`, `job_running: bool`,
    `error: Option<UiError>`
- `ModalVm::ConfirmSkillRemoval(Box<ConfirmSkillRemovalVm>)`:
  - `skill_name`, `source_path`, `target_agent`, `target_scope`,
    `command_after`/description, `can_remove: bool`, `job_running`, `error:
    Option<UiError>`.
- Actions:
  - `SkillProjectSelected(String)` (stable project/folder path),
    `ChooseSkillProjectFolder`, `SkillProjectFolderPicked(Option<PathBuf>)`
    (controller message)
  - `OpenSkillMigration { scope: SkillScopeVm, path: String, migrate_to_agents:
    bool }`, `CloseSkillMigration`, `SkillMigrationAgentChanged(String)`,
    `SkillMigrationScopeChanged(SkillScopeVm)`,
    `SkillMigrationForceToggled(bool)`, `ApplySkillMigration`
  - `ConfirmSkillRemoval`, `KeepSkillRemoval` (or `DismissSkillRemoval`)
- Keep `SkillExportVm` shape; mapping produces separate User and Project export
  values.

### Controller (`unity-hub-controller`)

- Skills state:
  - Split `skill_rows` into `skill_user_rows: Loadable<Vec<GhSkill>>` and
    `skill_project_rows: Loadable<Vec<GhSkill>>`; `ReadKind::SkillUserList`
    (`read:skill-user-list`) and `ReadKind::SkillProjectList`
    (`read:skill-project-list`) with independent retry handling.
  - `skill_project_path: Option<PathBuf>` selected raw path, plus
    `skill_project_git_root: Option<PathBuf>` cached from
    `util::git_repo_root`. A `skill_project_initialized: bool` guard sets the
    initial selection from `git_repo_root_context()` once at boot (or first
    Skills entry); navigation, Refresh, and job-completion reloads never reset
    a user-chosen project. A selected path that later disappears stays
    selected and shows an explanatory note until the user chooses another.
  - Load `projects` on Skills entry if not loaded; derive project options from
    `Project.title/path` + registered flag, appending the selected custom path
    when not registered.
  - `load_skills_page(force)` starts the projects read as needed, always starts
    the User read, and starts the Project read only when a selected Git root
    exists (otherwise Project state is Idle/empty with `project.note`).
  - Actions/messages select a project (registered/folder) and reload project
    skills; folder picker uses `rfd::AsyncFileDialog::pick_folder`; resolve to
    Git root via `git_repo_root`, validate directory exists.
- Install form: `skill_project_root` now refers to the selected project's Git
  root; install scope Project passes that root as `cwd` (and errors if none);
  agent defaults to `universal`. Update command runs `gh skill update --all`
  with cwd = selected project Git root when available else user home (so it
  never accidentally updates an unrelated app-cwd repo); preview shows that
  working directory in `update_cwd_note`.
- Cross-agent classification and export:
  - `skills.rs` `is_agents_folder_path`: true when path has `.agents/skills`
    components; `skill_row_vm` sets `cross_agent` and a scope-specific
    `migration_hint` for non-cross-agent paths (User: "Migrate to
    `~/.agents/skills` (cross-agent)"; Project: "Migrate to `.agents/skills` in
    this project (cross-agent)").
  - `export_install_commands` stays strict (validators + quoting) and is used
    separately for User and Project rows; Project export is empty when no
    project is selected.
- Migration:
  - Opening migration finds the source row by stable path/scope in the current
    loaded lists; if missing (stale UI) no-op/notice. `migrate_to_agents` starts
    prefilled with `agent = universal`, same scope, force false/default;
    Install to agent opens with target agent selected via picker.
  - Controller builds migration options/spec from row: GitHub-backed rows use
    repository+skill(+version/pin) source; non-GitHub/local rows use
    `--from-local` with the row's existing skill directory path. Target scope
    Project requires selected project Git root; otherwise disabled with note.
  - Apply validates form, starts a `gh-skill-migrate` job; keeps the migration
    state pending. On failure/cancel keeps/returns an error and clears pending
    removal. On success, reloads both skill lists. The authority for offering
    old-copy removal is the `gh skill list` metadata rule, not a hardcoded
    agent-directory map: offer removal only when the target scope differs from
    the source scope OR the target agent id is not present in the source row's
    `agent_hosts` (and the old source path still exists/validates as a skill
    directory). If the target scope matches and the target agent is in
    `agent_hosts`, treat the target as possibly sharing the source directory
    and do not offer removal. Add unit tests for both branches and path
    equality.
  - Confirm removal runs guarded `remove_skill_directory(skill_name, path)`:
    path exists and is a directory, final component matches sanitized skill
    name, path has a `skills` ancestor, contains `SKILL.md`, lies under user
    home or selected project Git root, and is not `/`/home; then
    `std::fs::remove_dir_all`. Errors become notifications; success refreshes
    lists. Keeping old copy just closes the modal.
  - Per-row migration action shows migration modal; `job_running` disables
    Apply/remove and shows job status.

### UI (`unity-hub-ui`)

- Page layout:
  1. Header/subtitle/Reload with hint about user vs selected project.
  2. **User skills** card: count, loading/error+Retry/empty/loaded; warning
     notice for non-GitHub copies; rows show name, pinned/version, agents,
     path, source; agent-specific rows show warning badge + recommendation hint
     and **Migrate to `.agents`** action; all rows show **Install to agent…**
     action.
  3. **Project skills** card: header trailing project pick_list + **Choose
     folder…**; selected path/Git root line; no-project/not-Git empty states;
     same row rendering/actions; count and warnings.
  4. **Install from GitHub** card: agent pick_list (`universal` first with
     hint "`universal` writes `.agents/skills` (recommended, cross-agent)");
     scope picker uses selected project root; command preview; Install button.
  5. **Update installed skills** card: command previews + working directory
     note + Preview/Update buttons.
  6. **Export install commands** card: separate User and Project command
     blocks with counts/skipped/warnings (Project block hidden/hinted when no
     project selected).
- Migration modal renders source info, agent picker, target scope picker with
  selected project note, force checkbox, exact command, Apply/Cancel; disabled
  while job runs. Removal confirmation renders old path + warning and
  Remove old copy (Danger) / Keep both (Secondary), with error display.
- Gallery fixtures cover: loaded user+project with cross-agent and
  agent-specific rows/recommendations, project picker state, no project / not
  Git project, migration modal (universal/local/GitHub source), removal
  confirmation, job running, loading/error/empty separately, export blocks.

### Documentation

- Update `docs/design/contract.md` skills inventory/contract (separate scopes,
  project picker, agent picker/recommendation, migration/removal safety,
  actions/messages, fixtures) and README features/prerequisites.

## Verification

- Unit tests: core scoped list argv and migration argv/validation/from-local
  directory checks; controller project selection/git-root resolution, separate
  reads/retries, cross-agent classification/recommendation, agent default/
  options, migration job spec/state transitions, overlap suppression, guarded
  removal (temp dirs, refuses unsafe paths/missing SKILL.md/outside roots),
  export separation; UI fixtures render and scope/project option helpers.
- Full gates: `cargo fmt --all -- --check`, `cargo test --workspace --locked`,
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo build
  -p unity-hub --locked`, Windows target check/clippy if available.
- Review pass after implementation; no live `gh` mutation in tests (pure spec/
  argv tests or isolated temp/fake where unavoidable).