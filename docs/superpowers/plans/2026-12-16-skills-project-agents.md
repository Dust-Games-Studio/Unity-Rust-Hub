# Skills Project Views, Agent Migration, and `.agents` Recommendation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give the Skills screen separate User and selected-Project views, let users install/migrate existing skills to other agents or scopes, and recommend/perform migration to cross-agent `.agents/skills` with confirmed removal of the old copy.

**Architecture:** Keep the layer rules: `unity-core::toolchain::gh_skill` builds/parses all `gh skill` calls and validates tokens/migration sources; `unity-hub-model` defines the separated skill views, project picker, agent list, migration/removal modal VMs, and actions; controller owns project selection state, two independent `LoadState`s, the migration job, and guarded filesystem removal; UI renders two stacked skill cards, project/agent pickers, export blocks, and the two new dialogs.

**Tech Stack:** Rust 2021, iced 0.15-dev, `gh skill` preview CLI, existing `CommandSpec`/`JobManager`, `rfd` folder picker, model/controller/UI fixtures.

**Spec:** `docs/superpowers/specs/2026-12-16-skills-project-agents-design.md`

## Global Constraints

- Layer rules from `AGENTS.md`: no UI CLI argv/JSON/`UnityError`/filesystem operations; `unity-core` has no iced. All child processes use `CommandSpec` argv and `ToolCli`/`process::hidden` conventions; never interpolate into a shell string.
- Every user/list-derived token reaching argv or a filesystem delete is validated; list data is untrusted.
- Migrations/installs/updates run through `JobManager`; one job at a time; never remove an old copy without explicit confirmation; never remove when destination may share the source path (`same scope && target agent in source agent_hosts`), and validate path checks before `remove_dir_all`.
- No test may spawn a live mutating `gh` command; test scoped list/migration argv and specs purely, or use temp test directories (never live home/gh skill mutation). Do not touch the real user's `~/.agents`/`~/.config` in tests.
- Existing fixtures and `every_fixture_renders` cover every new state; update `docs/design/contract.md` and README as part of the feature.
- Tokens/components only; no new raw colors/spacing literals; keep existing `universal`/`.agents` default recommendation wording.
- Conventional commits, imperative lower-case subject.

## Review Focus

- **Project selection safety/context:** selected project survives navigation/Refresh/job reloads; project reads use the selected folder's Git root; no-project and not-Git folders show notes; install/update never accidentally target the Hub launch cwd when another project is selected.
- **Removal safety:** confirm only after a successful migration; suppress when target scope matches and target agent is in source `agent_hosts`; reject symlinks, missing `SKILL.md`, paths outside allowed roots, path/file-name mismatch, or root/home deletion; errors are reported without crashing.
- **Independent read states/retries:** User and Project reads load/error/retry independently; project change resets only Project read; stale errors never hide the other list.
- **Migration command fidelity/security:** GitHub-backed rows use repo/version/pin source; local/non-GitHub rows use `--from-local` skill directory; target agent/scope/force exact argv; option-like names rejected/quoted; supported agents include `universal` first and dotted ids.
- **UI edge cases/layout:** project picker handles registered + custom selected path; no project/not-Git/project read error states; agent picker default universal; export blocks separate; migration/removal modals disable controls while jobs run; long paths/commands wrap.

---

### Task 1: Core `gh skill` scoped listing, agent table, and migration commands

**Files:**
- Modify: `crates/unity-core/src/toolchain/gh_skill.rs`

**Interfaces:**
- Produces:
  - `pub fn list_scoped(cli: &ToolCli, scope: Option<GhSkillScope>, cwd: Option<&Path>) -> Result<Vec<GhSkill>, UnityError>`; keep `pub fn list(cli, cwd)` as wrapper calling `list_scoped(cli, None, cwd)`.
  - `pub fn supported_agents() -> Vec<String>`; `pub const SUPPORTED_AGENTS: &[&str]` containing gh's documented agent ids with `"universal"` first (include `opencode`, `claude-code`, `cursor`, `codex`, `github-copilot`, `antigravity2.0`, etc.).
  - `pub struct GhSkillMigrationOptions { pub source: GhSkillMigrationSource, pub agent: Option<String>, pub scope: GhSkillScope, pub force: bool }`
  - `pub enum GhSkillMigrationSource { Repository { repository: String, skill: String, version: Option<String>, pinned: bool }, LocalDirectory { path: std::path::PathBuf, skill: String } }`
  - `pub fn migration_args(options: &GhSkillMigrationOptions) -> Result<Vec<String>, UnityError>`
  - `pub fn migration_spec(cli: &ToolCli, options: &GhSkillMigrationOptions, cwd: Option<&Path>) -> Result<CommandSpec, UnityError>`
  - `pub(crate) fn migration_spec_at(program: &Path, options: &GhSkillMigrationOptions, cwd: Option<&Path>) -> Result<CommandSpec, UnityError>`

- [ ] **Step 1: Write failing core tests** in `gh_skill.rs` tests:
  - `list_scope_args_are_exact`: None -> `["skill","list","--json","skillName,sourceURL,scope,pinned,path,version,agentHosts"]`; Some(User) -> `["skill","list","--scope","user","--json",...]`; Some(Project) -> project scope arg.
  - `supported_agents_puts_universal_first_and_includes_dotted_ids`: first is `"universal"`, contains `"opencode"`, `"claude-code"`, `"antigravity2.0"`, no duplicates.
  - `migration_argv_repository_covers_unpinned_pinned_and_force`: unpinned version `v1.10.1` -> `skill install vercel-labs/skills find-skills@v1.10.1 --agent universal --scope user`; pinned version `v2.106.1` -> `skill install cli/cli gh --pin v2.106.1 --agent opencode --scope project --force`; pinned empty version -> bare `gh` (no `--pin`); rejects invalid repo/skill/version/agent.
  - `migration_argv_local_uses_from_local_and_validates_directory`: temp dir with `SKILL.md` -> `skill install <path> ask-matt --from-local --agent universal --scope user`; force/scope/agent flags exact; temp dir without `SKILL.md` and nonexistent path -> error `INVALID_INPUT`; invalid tokens rejected.
  - `migration_spec_at_sets_prompt_env_and_cwd`: program `/usr/bin/gh` (never spawned), options target agent/scope/force, cwd `/tmp/project` -> args include `skill install ...`, env has `GH_PROMPT_DISABLED=1`, `GH_NO_UPDATE_NOTIFIER=1`, `NO_COLOR=1`, `spec.cwd == Some(/tmp/project)`.
- [ ] **Step 2: Run tests to verify failure**
  - Run: `cargo test -p unity-core -- gh_skill`
  - Expected: compile failures for missing functions/types.
- [ ] **Step 3: Implement**
  - Add `LIST_FIELDS`; helper `fn list_args(scope: Option<GhSkillScope>) -> Vec<String>` and test/public wrapper. `list_scoped` builds via `build_spec(cli, args, cwd)`. Keep missing gh detail behavior.
  - Add `SUPPORTED_AGENTS` (copy every documented `--agent` id from `gh skill install --help`, with `universal` first) and `supported_agents()`.
  - Implement `migration_args` with validation:
    * Repository source: validate repository, skill token required, version if present via `validate_gh_skill_version`; unpinned version appends `@<version>` to skill token, pinned version emits `--pin`; build `skill install <repo> <skill> [--pin]` then optional `--agent <validated>` then `--scope project|user` then `--force`.
    * LocalDirectory source: require path exists, is a directory, and `path.join("SKILL.md").is_file()`; validate skill token required, optional agent; build `skill install <path> <skill> --from-local [--agent] --scope ... [--force]`.
  - Add `spec_with_env`/`build_spec_at` so `migration_spec_at` builds a spec for an explicit program (env `NO_COLOR`, `GH_PROMPT_DISABLED`, `GH_NO_UPDATE_NOTIFIER`, cwd) without resolving `gh`; `migration_spec` resolves via `ToolCli` then uses the same builder.
- [ ] **Step 4: Verify and commit**
  - Run: `cargo test -p unity-core -- gh_skill && cargo clippy -p unity-core --all-targets -- -D warnings`.
  - `git add crates/unity-core/src/toolchain/gh_skill.rs && git commit -m "feat(core): scope gh skill listing and add migration commands"`

---

### Task 2: Separate User/Project skill views, project picker, and split exports

**Files:**
- Modify: `crates/unity-hub-model/src/view.rs`, `crates/unity-hub-model/src/action.rs`, `crates/unity-hub-controller/src/app.rs`, `crates/unity-hub-controller/src/skills.rs`, `crates/unity-hub-ui/src/pages/skills.rs`, `crates/unity-hub-ui/src/fixtures.rs`

**Interfaces:**
- Consumes: Task 1 `gh_skill::list_scoped`, `GhSkillScope`, `is_agents_folder_path` not yet core (add controller helper).
- Produces model:
  - `SkillsVm { user_skills: LoadState<Vec<SkillRowVm>>, project_skills: LoadState<Vec<SkillRowVm>>, project: SkillProjectVm, install: SkillInstallFormVm, update_command: String, update_dry_run_command: String, update_cwd_note: Option<String>, job_running: bool, user_export: SkillExportVm, project_export: SkillExportVm }`
  - `SkillProjectOptionVm { path: String, label: String, git_root: Option<String>, registered: bool }`; `SkillProjectVm { options: Vec<SkillProjectOptionVm>, selected_path: Option<String>, selected_label: Option<String>, git_root: Option<String>, note: Option<String> }`
  - `SkillRowVm` gains `scope_kind: SkillScopeVm`, `cross_agent: bool`, `migration_hint: Option<String>`.
  - Actions: `SkillProjectSelected(String)`, `ChooseSkillProjectFolder`; controller `Message::SkillProjectFolderPicked(Option<PathBuf>)`.
- Produces controller helpers: `skills::is_agents_folder_path(path: &str) -> bool`, `skills::skill_row_vm(skill: &GhSkill, scope: SkillScopeVm) -> SkillRowVm`; App fields `skill_user_rows`, `skill_project_rows`, `skill_project_path: Option<PathBuf>`, `skill_project_git_root: Option<PathBuf>`, `skill_project_initialized: bool`; `fn skill_scope_cwd(&self, scope: SkillScopeVm) -> Option<PathBuf>`, `fn skill_update_cwd(&self) -> Option<PathBuf>`.

- [ ] **Step 1: Write failing tests**
  - In `skills.rs`: `is_agents_folder_path_matches_only_agents_skills`: true for `/home/a/.agents/skills/foo`, `/repo/.agents/skills/foo`; false for `~/.config/opencode/skills/foo`, `~/.claude/skills/foo`; `skill_row_vm_marks_scope_cross_agent_and_recommendation`: User `.config/opencode/skills/ask-matt` -> `scope_kind User`, `cross_agent false`, non-empty `migration_hint` mentioning `~/.agents/skills`; Project `.agents/skills/foo` -> cross_agent true no hint; Project `.opencode/skills/foo` hint mentions project `.agents/skills`; export tests continue passing.
  - In `app.rs`:
    * `skills_project_selection_initializes_once_and_persists`: temp Git repo root cwd? Avoid changing global cwd; test boot uses `skill_project_initialized`; set `skill_project_initialized=true`, `skill_project_path=Some(repo)`, `skill_project_git_root=Some(repo)`; navigate Skills / Refresh / call `load_skills_page(true)` and assert selection unchanged; then `Message::SkillProjectFolderPicked(Some(nested))` selects nested path and resolves git root to repo.
    * `selecting_project_resets_and_loads_project_read_only`: set user rows Ready and project rows Ready; call project folder picked for a new temp git repo; assert `skill_project_rows.loading` true and `skill_user_rows` untouched; selected path/git_root/options contain selected record.
    * `skill_reads_are_independent_and_retry_scoped`: set one error each/note retry; VM `user_skills` and `project_skills` error actions target `read:skill-user-list`/`read:skill-project-list`.
    * `project_scope_install_uses_selected_git_root`: selected project git root Some; VM install project_scope_available true and project_scope_path root; `skill_scope_cwd(SkillScopeVm::Project)`/`skill_update_cwd()` return root; with project none, project install options Err and VM note present; set `skill_scope=Project`, path none -> options Err.
    * `skills_vm_exposes_separate_exports_and_project_picker`: seed user + project GhSkill rows (one local `.config/opencode` and one project `.agents`); VM user_skills/project_skills counts, `user_export.command` only user, `project_export.command` only project; project options include registered projects plus selected custom path; `update_cwd_note` mentions selected root.
  - In UI `pages/skills.rs` tests: `project_choice_options_are_unique_and_include_selected_custom_path`? Implement pure helper if needed; at least existing render fixtures.
- [ ] **Step 2: Run tests to verify failure**
  - Run: `cargo test -p unity-hub-controller -- is_agents_folder_path skill_row_vm_marks_scope skills_project_selection selecting_project_resets skill_reads_are_independent project_scope_install_uses skills_vm_exposes_separate`
  - Expected: missing fields/types/functions.
- [ ] **Step 3: Implement model/controller backend**
  - Update `view.rs`/`action.rs` types/signatures above; update `SkillRowVm` construction in fixtures/controller.
  - In `skills.rs` implement path component check for `.agents` followed by `skills` (cross-platform Path components), `skill_row_vm(skill, scope)` setting scope_kind/cross_agent/migration_hint; keep export strict/validating (existing tests unchanged except construction signature).
  - In `app.rs`:
    * App fields replace `skill_rows` with `skill_user_rows` and `skill_project_rows`; add project selection fields; initialize at boot once (`skill_project_initialized=true`, path/git_root from `git_repo_root_context()`); `skill_agent_input` stays as is for Task 3.
    * `ReadKind` replace `SkillList` with `SkillUserList` (`read:skill-user-list`) and `SkillProjectList` (`read:skill-project-list`); messages `SkillUserListLoaded`/`SkillProjectListLoaded`; handlers independent load/fail/retry; `ui_error` SkillList retry fallback covers both read kinds.
    * `load_skills_page(force)`: ensure `projects` read starts if `should_start(force)`; always start user list (`list_scoped(cli, Some(User), None)`); if `skill_project_git_root` Some start project list (`list_scoped(cli, Some(Project), Some(&root))`); else reset project rows to Idle; never reset selected project once initialized.
    * `SkillProjectSelected(path)` / `SkillProjectFolderPicked(Some(path))`: validate path is existing directory; set `skill_project_path`, `skill_project_git_root = git_repo_root(path)`; reset only `skill_project_rows`; start project list read if git root Some; refresh VM. `ChooseSkillProjectFolder` uses `rfd::AsyncFileDialog::pick_folder()` with title "Choose a project folder or Git repository".
    * VM `SkillProjectVm`: options from `self.projects.data` (registered: label title + path, git_root via `git_repo_root`), plus selected path if not registered; selected label/path/git_root and note: no project selected vs selected dir not in Git vs selected path missing.
    * Install form `project_scope_available` from `skill_project_git_root.is_some()`, path root display, note; `skill_scope_cwd(scope)` = project git root for Project, home dir for User; `skill_update_cwd()` = project git root if Some else home dir; `start_skill_install_from_repo` uses target-scope cwd; `start_skill_update` uses `skill_update_cwd`; VM update_cwd_note names that directory; exports computed separately from user and project row VMs.
    * Update job completion/retry/error mappings and tests referencing `skill_rows`/`SkillList` (replace with user/project where appropriate); no live gh calls in tests.
- [ ] **Step 4: Implement UI page and fixtures**
  - Rewrite `pages/skills.rs` layout: page header; **User skills** card; **Project skills** card with project pick_list + Choose folder button, selected path/Git root/note hints, project-specific loading/error/empty/ready states; keep install card using selected project scope note/path; update card with `update_cwd_note`; export card with separately labeled User and Project blocks (each command/skip/warnings; project empty hint when no project). Skill rows show recommendation badge/hint for `!cross_agent` (migration action buttons are Task 3), pinned/version/agents/path/source warnings; omit redundant scope badge since cards separated.
  - UI project picker: define a small UI `ProjectChoice` wrapper around `SkillProjectOptionVm` implementing Clone/PartialEq/Display (`label — path`); pick_list options; selected from `vm.project.selected_path`; on_select emits `UiAction::SkillProjectSelected(choice.path)`. Show folder button using `UiAction::ChooseSkillProjectFolder`.
  - Update fixtures: new `skills_vm(...)`, user/project rows with cross_agent/hint fields, project picker options/selected/no-project/not-git variants, separate exports; update all skill fixtures and screen-state names; add fixtures "Skills · project not a git repo", "Skills · no project selected"; keep every_fixture_renders passing.
- [ ] **Step 5: Verify and commit**
  - Run: `cargo test -p unity-hub-controller -p unity-hub-ui -p unity-hub-model && cargo clippy --workspace --all-targets -- -D warnings`.
  - `git add crates/unity-hub-model/src/view.rs crates/unity-hub-model/src/action.rs crates/unity-hub-controller/src/app.rs crates/unity-hub-controller/src/skills.rs crates/unity-hub-ui/src/pages/skills.rs crates/unity-hub-ui/src/fixtures.rs && git commit -m "feat(skills): separate user and project skill views with project picker"`

---

### Task 3: Agent picker, `.agents` recommendation, migration job, and confirmed old-copy removal

**Files:**
- Modify: `crates/unity-hub-model/src/view.rs`, `crates/unity-hub-model/src/action.rs`, `crates/unity-hub-controller/src/app.rs`, `crates/unity-hub-controller/src/skills.rs`, `crates/unity-hub-ui/src/pages/skills.rs`, `crates/unity-hub-ui/src/modals.rs`, `crates/unity-hub-ui/src/fixtures.rs`

**Interfaces:**
- Consumes: Task 1 `GhSkillMigrationOptions`, `GhSkillMigrationSource`, `migration_args`, `migration_spec`, `supported_agents`; Task 2 `SkillProjectVm`, row fields, split exports.
- Produces model:
  - `SkillInstallFormVm` gains `agent_options: Vec<String>` (default selected `"universal"`).
  - Modal VMs:
    * `ModalVm::SkillMigration(Box<SkillMigrationVm>)` with fields `source_name, source_path, source_scope: SkillScopeVm, source_agents: Vec<String>, github_backed: bool, repository: Option<String>, version: String, pinned: bool, agent: String, agent_options: Vec<String>, scope: SkillScopeVm, project_scope_available: bool, project_scope_path: Option<String>, project_scope_note: Option<String>, force: bool, command: String, can_apply: bool, job_running: bool, error: Option<UiError>`.
    * `ModalVm::ConfirmSkillRemoval(Box<ConfirmSkillRemovalVm>)` with `skill_name, source_path, target_agent, target_scope, can_remove: bool, job_running: bool, error: Option<UiError>`.
  - Actions: `OpenSkillMigration { scope: SkillScopeVm, path: String, migrate_to_agents: bool }`, `CloseSkillMigration`, `SkillMigrationAgentChanged(String)`, `SkillMigrationScopeChanged(SkillScopeVm)`, `SkillMigrationForceToggled(bool)`, `ApplySkillMigration`, `ConfirmSkillRemoval`, `KeepSkillRemoval`.
  - Controller helper in `skills.rs`: `pub fn remove_skill_directory(skill_name: &str, path: &Path, allowed_roots: &[PathBuf]) -> Result<(), UnityError>`.
- Produces controller state/jobs: `Modal::SkillMigration(Box<SkillMigrationState>)`, `Modal::ConfirmSkillRemoval(Box<ConfirmSkillRemovalState>)`, `PendingSkillMigration`, job kind `"gh-skill-migrate"`, messages/actions mapped as above; `skill_agent_input` defaults to `"universal"`; migration/removal modal VMs in `modal_vm()`; pure helpers `fn skill_migration_options(&self, state: &SkillMigrationState) -> Result<GhSkillMigrationOptions, UnityError>` and `fn skill_scope_cwd(&self, scope: SkillScopeVm) -> Option<PathBuf>` (from Task 2) so tests assert migration options/argv without spawning gh.
- [ ] **Step 1: Write failing tests**
  - `skills.rs`: `remove_skill_directory_removes_only_safe_skill_dirs`: temp home/project roots; create `<root>/.agents/skills/ask-matt/SKILL.md` and sibling; remove succeeds and leaves sibling; rejects path outside allowed roots, symlink, missing `SKILL.md`, wrong final component, root/home path, missing dir; errors have code `SKILL_REMOVE_FAILED`.
  - In `app.rs`:
    * `supported_agents_are_exposed_with_universal_default`: boot VM install agent == "universal", `agent_options` contains universal/opencode/claude-code/antigravity2.0; `SkillAgentChanged` updates command.
    * `opening_migration_prefills_universal_for_migrate_or_selects_requested_agent`: seed user row `.config/opencode/skills/ask-matt`; `OpenSkillMigration{scope:User,path, migrate_to_agents:true}` opens modal with agent universal and scope User; `migrate_to_agents:false` opens modal default universal too (or chosen target via action) and command; for local row command contains `--from-local` + path; for GitHub row command contains `owner/repo` + version/pin and no `--from-local`; Project target scope disabled/note when no selected project git root; stale path no-op/notice.
    * `migration_job_uses_validated_spec_and_confirmation_rule`: pure helper tests (no spawning live gh): call `app.skill_migration_options(&state)` and `gh_skill::migration_args`; test overlap suppression: target scope same and target agent in source `agent_hosts` -> no removal confirmation; target universal from `.opencode` source -> pending removal offered; target scope differs -> offered; source missing -> not offered.
    * `migration_job_completion_opens_removal_confirmation_without_deleting`: create temp source skill dir; set pending migration; call `handle_finished_job("gh-skill-migrate", JobState::Succeeded, None, None)`; assert ConfirmSkillRemoval modal exists, source dir still present; on `Message::ConfirmSkillRemoval`, dir deleted and modal closed; `KeepSkillRemoval` keeps dir and closes; `Failed` keeps/cancels clears pending and does not offer removal; removal error surfaces error.
    * `project_scope_install_and_update_specs_use_selected_root`: `skill_install_options` still validates; install/update cwd helpers (from Task2) used by migration spec; project target requires selected git root.
  - In UI `modals.rs`/fixtures: fixtures for `Modal · skill migration` (repo and local), `Modal · confirm skill removal`; tests render via fixtures; row actions emitted in page unit helper maybe `migration_actions(row)` returns buttons/actions; test agent options/default and cross-agent recommendation text.
- [ ] **Step 2: Run tests to verify failure**
  - Run: `cargo test -p unity-hub-controller -- remove_skill_directory supported_agents_are_exposed opening_migration migration_job project_scope_install_and_update`
  - Expected: missing types/functions/modal variants.
- [ ] **Step 3: Implement controller/model/core integration**
  - Add model modal VMs/actions, `agent_options`; update `ModalVm` and action mapping.
  - Default `skill_agent_input = "universal"`; `skills_vm` fills `agent_options: gh_skill::supported_agents()`.
  - Controller modal state structs:
    * `SkillMigrationState { source_scope, source_path: PathBuf, source_name, source_agents, github_backed, repository, version, pinned, agent: String, scope: SkillScopeVm, force: bool, error: Option<UnityError> }`
    * `ConfirmSkillRemovalState { skill_name, source_path: PathBuf, allowed_root: PathBuf, target_agent, target_scope, error: Option<UnityError> }`
    * `PendingSkillMigration { source_name, source_path, source_scope, source_agents: Vec<String>, target_agent, target_scope, allowed_root }`
  - `OpenSkillMigration`: find row in current loaded user/project rows by scope+path; builds state; `migrate_to_agents` sets scope=source scope, agent=universal; non-migrate opens with agent universal too and user can pick; validate source row exists; if target scope Project requires selected project git root (VM note/disable); set Modal::SkillMigration.
  - VM `skill_migration_modal_vm` builds exact command via helper `skill_migration_options(&state)` + `gh_skill::migration_args` (fallback static); `can_apply = !job_running && valid && target project available`; `confirm_skill_removal_vm` maps modal state with error/action text.
  - Actions handlers: `CloseSkillMigration` closes; agent/scope/force edits update state; `ApplySkillMigration` validates and builds `migration_spec(&ToolCli{name:"gh"}, &options, target_cwd)` with cwd selected git root for Project or home dir for User; starts job `"gh-skill-migrate"` and records pending.
  - Job completion:
    * Succeeded: take pending; close SkillMigration modal; reload both skill reads; if old path exists/validates AND removal rule allows (target_scope != source_scope OR !source_agents.contains(target_agent)) -> open `ConfirmSkillRemoval` with allowed_root (selected project git root for project source else home dir, capture before); else notice/no removal.
    * Failed: keep migration modal open if still open, set error from job error; clear pending. Cancelled: close or keep with no error; clear pending; no removal offer.
  - `ConfirmSkillRemoval`: if modal exists and !job_running: call `remove_skill_directory(&skill_name, &source_path, &[allowed_root])`; Ok -> close modal and reload; Err -> set modal.error; keep modal open. `KeepSkillRemoval` closes modal; reload maybe.
  - `skills.rs` implement guarded remove function with canonicalization/symlink checks/root containment/SKILL.md/skills ancestor/final component; all failures return `UnityError` code `SKILL_REMOVE_FAILED` with detail; unit tests use temp dirs and never touch real home.
- [ ] **Step 4: Implement UI**
  - In `pages/skills.rs`:
    * install card agent text field -> `pick_list` over `install.agent_options` (selected `install.agent`), hint universal recommendation; `SkillAgentChanged`.
    * skill row actions: if `!row.cross_agent` show badge/hint recommendation + secondary `Migrate to .agents` button -> `OpenSkillMigration{scope: row.scope_kind, path: row.path, migrate_to_agents:true}`; all rows show `Install to agent…` -> `OpenSkillMigration{migrate_to_agents:false}`. Disable when job_running (button on_press_maybe). Include stable path/scope.
  - In `modals.rs`: add `ModalVm::SkillMigration`/`ConfirmSkillRemoval` dispatch and render functions:
    * Skill migration dialog: source info (name/scopes/agents/repo or local path), agent pick_list, target scope segmented (Project disabled if unavailable + note), force checkbox, exact command block, error, Cancel/Apply; disabled while job running; close button `CloseSkillMigration`.
    * Confirm removal dialog: warning notice names source path and target agent/scope, explains old copy remains until removed, error, `Keep both` (Secondary) and `Remove old copy` (Danger); disabled while job running? job is finished, can_remove.
  - Update fixtures for new modal VMs and skill fixtures (row actions don't need fixture state except job running); add fixtures `Modal · skill migration`, `Modal · skill migration (local)`, `Modal · confirm skill removal`, `Skills · migration running` as needed; update imports/list.
- [ ] **Step 5: Verify and commit**
  - Run: `cargo test -p unity-core -p unity-hub-controller -p unity-hub-ui && cargo clippy --workspace --all-targets -- -D warnings`.
  - `git add crates/unity-hub-model/src/view.rs crates/unity-hub-model/src/action.rs crates/unity-hub-controller/src/app.rs crates/unity-hub-controller/src/skills.rs crates/unity-hub-ui/src/pages/skills.rs crates/unity-hub-ui/src/modals.rs crates/unity-hub-ui/src/fixtures.rs && git commit -m "feat(skills): migrate or install skills to other agents"`

---

### Task 4: Documentation and full verification

**Files:**
- Modify: `docs/design/contract.md`, `README.md`

- [ ] **Step 1: Update `docs/design/contract.md`** Skills inventory/contract sections: two stacked cards and independent User/Project reads (`read:skill-user-list`, `read:skill-project-list`), project picker (registered + folder, Git-root resolution, session persistence), agent picker/default universal, cross-agent `.agents` recommendation, migration/removal modal VMs/actions/jobs and guarded delete safety, separate exports, fixtures list. Keep state inventory accurate.
- [ ] **Step 2: Update `README.md`** Skills feature bullets: separate user/project views, project picker, agent picker and `.agents` recommendation, migration with confirmed old-copy removal, export blocks; prerequisites mention `gh skill` project scope/Git roots if relevant.
- [ ] **Step 3: Run full verification gates**
  - Run: `cargo fmt --all -- --check`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo build -p unity-hub --locked`.
  - Also `cargo check --workspace --all-targets --locked --target x86_64-pc-windows-msvc` and clippy for that target when available.
  - Expected: all pass; no live gh mutation tests.
- [ ] **Step 4: Commit**
  - `git add docs/design/contract.md README.md && git commit -m "docs: document skills project and agent migration"`