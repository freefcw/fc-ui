# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Migrated from the `fc-gpui` fork to official crates.io `gpui` 0.3 (with
  `gpui_platform` 0.3 for examples and headless visual tests). Existing
  `accessibility`, `image-format-*`, `image-default-formats`, and `image-rayon`
  feature flags are preserved as backwards-compatible no-ops.
- Updated `fc-ui` internals, examples, and tests for official GPUI 0.3 APIs
  (`Anchor`, `gpui_platform::application()`, `App::open_window(...).detach()`,
  `Window::focus(&handle, cx)`, `ScrollHandle::max_offset()` returning `Point`,
  `on_scroll`, and `HeadlessAppContext`).
- Replaced fork-only `Animation::with_delay` usage with a local
  `delayed_animation` helper in `fc_ui::animations`.

### Removed

- Removed fork-only `gpui_ext` re-exports (`BlendMode`, `conic_gradient`,
  `multi_stop_linear_gradient`, `radial_gradient`) and the
  `gpui_extensions_showcase` example.

## [0.10.0] - 2026-12-11

### Added

- `Icon::with_timed_transformation`, `Icon::spin`, and `Icon::pulse` for
  retained-scene GPU-driven SVG animations, plus prelude/gpui_ext re-exports of
  `Easing`, `TimedTransformation`, `Transformation`, and `heartbeat`.
- `DropZone::can_drop` for typed drop-payload filtering that preserves active
  drags for ancestor drop targets when returning `false`.
- `ToolbarButton::action`, `MenuItem::action`, and `Menu::action_focus` for
  render-time GPUI `Action` binding (plus `Action` re-exported from
  `gpui_ext`/`prelude`), automatically tracking live focus and availability
  changes across persistent `Toolbar` / `MenuBar` views while `MenuBar`
  preserves the pre-open focus target.
- Host semantic colors via `TokenOverrides`, `Theme::with_overrides`, and
  `install_token_overrides` / `clear_token_overrides`. `use_theme` merges the
  overrides onto the active preset, and `install_theme` leaves them in place.
- `ValidationCode` on `ValidationError`. Built-in rules set a stable code
  (`Required`, `MinLength`, `MaxLength`, `MinValue`, `MaxValue`, `Pattern`,
  `InvalidPattern`, `Format`, `Custom`) while `message` stays the existing
  English sentence.
- `input_field_semantics`, `textarea_field_semantics`, and
  `apply_field_semantics` next to `wire_actions`. Custom shells get the same
  role, label, masked password value, placeholder, disabled, required, and
  invalid attributes as `Input` and `Textarea`, which now call the helpers.
  Password semantics stay masked even when the visibility toggle reveals
  the text visually.
- `NumberStepper`, a stateless `[-] label [+]` control whose label is
  caller-formatted. It is separate from the wizard `Stepper` and from
  `NumberInput`, which owns and formats an `f64`. Enabled buttons are tab
  stops with visible focus, and Enter or Space activates them. `aria_label`
  names the group; without it, assistive technology uses the visible value.

- Tokenized virtual-table page requests, stale-result rejection and explicit
  failure completion; optional remote-search callbacks and per-column row
  comparators for `DataTable`/`DataGrid`. Replacing the comparator of the
  active sort column reorders rows immediately and reports the cleared
  selection to `on_selection_change`.
- `FileTree::presentation_resolver` for custom file icons and colors, with
  `FileNode::presentation` preserving the built-in defaults.
- `AudioPlayback` and `AudioPlayerState::new_with_backend` for host-owned
  playback implementations and device-independent tests.
- `TextValidationRules` and typed textarea builders express text-only
  constraints; legacy `ValidationRules` entry points remain supported.
- Shared internal foundations for previously duplicated implementations:
  `EditCore` (text editing state machines), `overlay_shell` (focus guard,
  dismiss timing, backdrops, menu panels), `chart_common`/`table_common`,
  `PlaybackCore`, slider view specs, and `VirtualListCore` for uniform and
  variable virtual lists.
- `init_command_palette` now binds up/down/enter/escape for the command
  palette, so the footer shortcut hints work by default; the palette focuses
  its search input on open and confirms the selection on `InputEvent::Enter`.
- `VariableVirtualList::invalidate_extents` to re-snapshot item extents after
  content changes; extent snapshots are now taken lazily on first layout/query
  instead of at construction.
- Behavior tests for `BottomSheet` (Escape close, focus capture/restore,
  backdrop dismissal) and expanded real-renderer visual smoke coverage for
  charts and sliders.

### Changed

- Upgraded `fc-gpui` dependency to `0.14.1` (dropping transitive `reqwest`
  dependencies when default features are disabled, bringing cached-view
  accessibility replay, SVG font registration, remote image size/timeout limits,
  atlas LRU eviction, `objc2-core-video`, `taffy 0.16.1`, and `wgpu 31.0.1`).
- `fonts::register_fonts` now batches Inter and JetBrains Mono into a single
  `add_fonts` call when both are enabled (with per-family fallback on error) to
  avoid duplicate font-generation bumps and SVG font cache invalidations.
- `Button::loading`, `Spinner`, indeterminate `CircularProgress`, and
  `PulseIndicator` now animate via GPUI's retained-scene
  `Svg::with_timed_transformation` without per-frame view re-renders or Taffy
  re-layouts.
- `Popover`, `Select`/`Combobox` (`anchored_dropdown`), `MenuBar`, and
  `HoverCard` now anchor via `Anchored::attach` so overlays flip cleanly to the
  opposite side of their trigger bounds instead of overlapping the trigger.
- `UniformVirtualList` now computes visible indices, `scroll_max` rounding, and
  viewport-relative item offsets in `f64` (matching upstream `uniform_list`) to
  stay accurate past the `f32` precision cliff on multi-million-row lists.
- `ToolbarButton` and `MenuItem` now carry a private dynamic action-binding
  field; construct them with `ToolbarButton::new` / `MenuItem::new` instead of
  struct literals (breaking).
- The tested accessibility list now includes Textarea and NumberStepper.
  Those checks were already in the suite; the public docs match them.
- `ValidationError` construction now includes `code`. Use
  `ValidationError::new` or `ValidationError::custom` instead of a struct
  literal (breaking). Built-in English messages are unchanged.
- Scroll containers resolve their implicit scroll handle and physics state
  during rendering so they survive view rebuilds. `ScrollContainer` and
  `ScrollList` now convert to GPUI `Component<ScrollContainer>` instead of
  `Stateful<Div>`; callers naming
  the former associated element type must update that annotation (breaking).
  Repeated containers created at the same call site (loops or shared helper
  functions) share state unless given distinct `.id(...)` values.
  `momentum` and `overscroll_bounce` apply to an explicit `with_physics` state
  regardless of builder order.
- Default table sorting consistently orders numbers before NaN and then text,
  preventing non-transitive comparisons in mixed columns. Virtual tables show
  search controls only when a remote-search callback is configured.
- `Input` no longer shows a green "Valid input" footer on blur when no
  validation rules or validating input type are configured (mirrors the
  documented `Textarea` gating).
- `MentionInput` cursor/selection updates are clamped like `Input`/`Textarea`,
  removing an out-of-bounds panic path.
- `BottomSheet` gains Escape-to-close and focus capture/restore, matching
  `Sheet` accessibility behavior.
- `confirm_dialog::Dialog` is renamed to `DialogFrame` (breaking).
- `fc_ui::prelude::ContextMenu` now re-exports
  `overlays::context_menu::ContextMenu` (alongside `ContextMenuItem`) instead
  of the removed legacy `navigation::menu::ContextMenu` (breaking).
- `ScrollPhysics` implementation moved from the `motion` capability to
  `capabilities::scroll::physics`; the `fc_ui::scroll_physics` public path is
  unchanged.
- Removed the unused public `InputState::tab_index` field and the sidebar
  actions `FocusNext`, `FocusPrevious`, and `ActivateItem` (breaking).
- `DatePickerState` fields are now private with getters (`selected_date()`,
  `selected_range()`, `is_open()`, …) and its mutators trigger re-render via
  `cx.notify()`; direct field access is no longer supported (breaking).
- `VideoPlayer` rendering is decomposed into private helpers (~718-line render
  reduced); `Input::render` is split into sync/shake/aria/element phases.
- Theme presets are built from a shared `from_colors` base (~700 lines of
  duplicated boilerplate removed; preset output verified byte-identical).

### Fixed

- Date inputs are documented as `MM/DD/YYYY` and reject impossible days,
  including February 31 and February 29 outside a leap year. The English
  error sentences are unchanged.
- `Chart` treats an axis `tick_count` of zero as one interval, so labels and
  grid lines stay at finite positions.
- Password input docs no longer claim a strength indicator.
- Editor platform input replaces each range once, respects explicit UTF-16
  ranges and records replacements as single undo transactions; IME selection
  offsets are interpreted relative to the composition.
- Editor shaping caches follow effective text runs, fonts and colors, so
  changing themes or syntax-color callbacks does not retain stale styling.
- Default uniform/variable virtual lists retain their scroll offset across
  renders; physics uses the final scroll handle regardless of builder order.
  Scroll containers connect implicit handles to physics, and
  `ScrollList::no_flex_grow` preserves existing configuration.
- Buttons preserve externally supplied focus handles and tab settings.
- Removing input/textarea builder overrides restores the original state
  configuration instead of leaving stale validation rules or erasing state
  metadata. Input-type defaults share one configuration path and replace only
  a placeholder, autocomplete hint or input mask still set to the previous
  type's default, so explicit values survive `input_type`/`password` changes.
- HTTP request deadlines include reading asynchronous request bodies and the
  full response instead of restarting after request-body buffering.
- Loading audio while muted keeps the playback backend muted and retains its
  configured speed.
- Crop selections use their rendered bounds for dragging.
- `Html` inline and block `em` font sizes now honor `base_font_size` and
  cascade like CSS (nested `em` multiplies against the effective parent size),
  and styled runs with explicit font sizes render at that size instead of being
  clamped to the block's base size. Invalid or non-finite font sizes are
  ignored. Note: `em` resolves against the component's base font size even
  inside headings, blockquotes and list items, whose renderer-applied variant
  sizes are not part of the resolution base.
- Animated presence uses the same exit timing for drawing and unmounting and
  cancels an exit when shown again. Zero toast capacity is normalized to one.
- Overlay exit timers keep weak references so a removed dialog cannot run a
  stale close callback against its replacement.
- `BottomSheet` restores the previous focus when unmounted programmatically,
  while preserving focus explicitly moved to another control by the host.
- Command palette Escape closes the palette while its search input is focused.
- The legacy `OTPInputState` name continues to support importing enum variants.
- `LineChart` and `AreaChart` retain their left-aligned legends after the shared
  legend extraction.
- Removed dead code: `InputState.tab_index`, image-viewer placeholder fields,
  sidebar unreachable focus highlight, command palette `recent_commands`,
  OTP/`hotkey_input` dead branches, and the double `fs::metadata` stat in file
  upload validation.

### Removed

- Legacy motion modules `animate` (`AnimationPreset`, `AnimationRepeat`,
  `KeyframeAnimation`, `StaggerConfig`, `Transition`, and preset functions) and
  `animation_coordinator` (`AnimationCoordinator`), along with
  `animations::spring_bounce` (breaking). Use GPUI's `Animation` and
  `motion::animations` helpers instead.
- Unused `StyledExt` helpers (`stack`, `row`, `glass`, `elevated`, `ring`);
  `StyledExt::center` remains (breaking).
- Deprecated, never-honored APIs: `InputType::Search` (use `SearchInput`),
  `InputMask::Custom`, `ToolbarButton::tooltip` (field and builder),
  `StatusItem::tooltip`, `TooltipState` and `Tooltip::{show_delay, hide_delay}`,
  `LoadingState::Loaded`, `VideoPlaybackState::Buffering`, `ImageViewerSize`,
  `confirm_dialog::Dialog` (use `DialogFrame`), and
  `navigation::menu::ContextMenu` (use `overlays::context_menu::ContextMenu`)
  (breaking).
- Unused and unhonored chart APIs: `DataPoint::xy`, `DataRange::with_padding`,
  `ChartPadding::all`, `ChartArea::screen_to_data`, `AxisPosition`,
  `LegendPosition`, `Axis::{label, position, show_ticks}` fields and builders
  (`label`, `position`, `left`, `right`, `top`, `bottom`, `show_ticks`), and
  `Legend::position` field and builders (`position`, `top`, `bottom`, `left`,
  `right`) (breaking).

### Security

- Refreshed locked dependency versions for `libz-sys` (1.1.30 -> 1.1.33,
  RUSTSEC-2026-0418/0544), `pulldown-cmark` (0.13.5 -> 0.13.6,
  RUSTSEC-2026-0433), `rustix` (1.1.5 -> 1.1.6, RUSTSEC-2026-0486),
  `async-executor` (1.14.0 -> 1.14.1), `pin-project-lite` (0.2.17 -> 0.2.19),
  and `serde`/`serde_core`/`serde_derive` (1.0.229 -> 1.0.230).

## [0.9.7] - 2026-11-02

### Added

- New opt-in `http-system-proxy` feature re-enables the operating system's
  proxy settings for the built-in HTTP client (macOS only). `HTTP_PROXY`-style
  environment variables keep working either way.

### Changed

- Upgraded `fc-gpui` to 0.13.0, picking up upstream fixes for text-system
  retention, cached-view repaints when inherited opacity changes, and
  executor-clock animation timing, plus the refreshed rustls/tokio chain.
- Upgraded `html5ever`/`markup5ever_rcdom` to 0.39 and `rodio` to 0.23.

### Fixed

- The built-in HTTP client (`SimpleHttpClient`) now honors the
  `RedirectPolicy` and `RequestTimeout` request extensions attached by
  `gpui::http_client`. Previously `NoFollow` requests were still redirected
  and caller deadlines were ignored. Requests that carry no explicit policy
  now default to `NoFollow`, matching the extension's documented default.

### Removed

- The pass-through features Cargo auto-generates for `reqwest`,
  `pulldown-cmark`, `html5ever`, `markup5ever_rcdom`, and `rodio`. Enable the
  semantic features (`http`, `markdown`, `html-render`, `audio`) instead.

## [0.9.6] - 2026-10-29

### Changed

- The audio and video players share one `format_time` helper. Both now render
  short timestamps zero-padded (`00:05` instead of the video player's previous
  `0:05`).
- Selection-highlight opacity is unified at `0.25` across Input, Textarea,
  MentionInput, InlineEdit, and Editor. MentionInput and InlineEdit previously
  used `0.2`; caret width, blink interval, multi-click window, and IME
  underline thickness now come from shared constants.

### Deprecated

- Animation abstractions currently unused within this repository
  (`AnimationPreset`, `KeyframeAnimation`, `StaggerConfig`, `Transition`,
  `AnimationRepeat`, `AnimationCoordinator`, `spring_bounce`) and unused
  helpers (`StyledExt::stack/row/glass/elevated/ring`,
  `Chart::screen_to_data`, `DataPoint::xy`, `DataRange::with_padding`,
  `ChartPadding::all`, `InputType::Search`, `InputMask::Custom`) are deprecated
  and will be removed in 0.10. External users should follow each API's
  deprecation note before migrating.

### Removed

- Six stale probe examples untouched since January (`click_test`,
  `gpui-scroll`, `test_element_id`, `debug_scroll`, `test_simple_scroll`,
  `mimic_scroll_container`).

### Internal

- Deduplicated the text-editing core: a shared caret-blink task helper now
  backs Input, Textarea, and Editor; shared visual constants and
  `text_util::selection_after_replacement` keep Input, Textarea, MentionInput,
  InlineEdit, and Editor consistent instead of per-file copies.
- Extracted shared input-family widgets: `input_shell_colors` (Input/Textarea
  variant colors) and `anchored_dropdown` (Select/Combobox overlay shell);
  `Select::render` delegates its dropdown to a dedicated `render_dropdown`.
- Consolidated slider math (`value_percentage`, `snap_to_step`,
  `horizontal/vertical_drag_percentage`, `keyboard_value`) shared by `Slider`
  and `RangeSlider`.
- Named the variable-list item layout budget separately from `CHUNK_SIZE` so
  item-count and pixel-budget constants can be tuned independently; behavior is
  unchanged.
- Added first state-level tests for `Select`, `Combobox`, and `InlineEdit`,
  plus `format_time` and IME selection-mapping unit tests.

## [0.9.5] - 2026-10-24

### Changed

- Upgrade the GPUI dependency to `fc-gpui` 0.12.0. Internal scroll handlers now use
  the upstream `ScrollEvent` name, while `fc_ui::gpui_ext::ScrollWheelEvent` and
  its prelude re-export remain available as a deprecated compatibility alias.
- Adopt Taffy 0.15 through the upgraded GPUI stack. The lockfile remains the same
  size apart from the upstream package and Taffy version updates.

## [0.9.4] - 2026-10-16

### Changed

- The GPUI dependency moves to `fc-gpui` 0.11.3. On macOS, closing a window no longer panics when AppKit delivers a mouse-move, key, drag, resize, or text-input event after the window handle has been taken and before `NSWindow.close()` runs (`MacWindowState.native_window already taken`). No source changes were required.

## [0.9.3] - 2026-10-09

### Added

- Tag-driven releases: pushing a `v*` tag runs a release workflow that verifies the tag matches the `Cargo.toml` package version, runs the CI test suite, publishes to crates.io, and creates a GitHub Release.
- `Textarea` gains accessibility semantics matching `Input`: `aria_label()`/`aria_description()` builders, `Role::MultilineTextInput`, and `aria_value`/`aria_placeholder`/`aria_disabled`/`aria_required`/`aria_invalid` on the field, so validation failures are announced to screen readers and not only shown visually.
- `Input` and `Textarea` now render the destructive border/hover/focus ring whenever validation has failed (previously only an explicit `.error(true)` changed the border), matching what `aria_invalid` already announced and standard web form behavior.
- `Textarea` now shares the validation machinery previously exclusive to `Input`: `validation_rules`/`min_length`/`max_length`/`required`/`custom_validator` builders, `TextareaEvent::Validate`, `on_validate` callbacks, validate-on-blur and validate-on-change, plus `max_length` truncation of typed and programmatically-set values (input rejected by the limit no longer emits a spurious `Change`). Validation is deferred while an IME composition is in flight and runs against the committed text afterwards. Automatic (blur/change-triggered) validation only runs when validation rules are configured, so existing unconfigured textareas render exactly as before; explicit `validate()` calls (e.g. from `Form`) always run. A footer row mirrors `Input`: `helper_text` and `show_character_count` render error/success/helper text alongside a live character counter that turns destructive at the limit.
- Validation primitives (`ValidationRules`, `ValidationError`) move to a new shared `capabilities::controls::validation` module used by both `InputState` and `TextareaState`; they are re-exported from `input_state` (and now `textarea_state`) so existing public paths keep working.
- `FormState::register_field` accepts both `Entity<InputState>` and `Entity<TextareaState>` via the new `FormField` enum, so multi-line fields participate in form validation; Enter-driven submission still only applies to single-line inputs.
- `InputState` and `TextareaState` expose IME composition state via `is_composing()` and `composition_char_count()`, and the `show_character_count` counter is composition-aware: in-flight composition text is shown separately (`138+5/140` instead of counting pinyin letters as content), and the counter turns destructive as soon as the composition would overflow the limit, before it is committed.
- `ThemeTokens` implements `Default` (light theme values), so downstream custom themes can be written as `ThemeTokens { primary: brand.into(), ..Default::default() }` instead of filling every field; the built-in theme constructors now use this internally.
- Typography design tokens on `ThemeTokens`: `text_xs`..`text_5xl` (12/14/16/18/20/24/30/36/48 px) and `leading_none`/`leading_tight`/`leading_snug`/`leading_normal`/`leading_relaxed`/`leading_loose` (1.0/1.25/1.375/1.5/1.625/2.0), filled by `apply_standard` for all 18 built-in themes. This completes the design-token scale planned in `GAP_ANALYSIS.md` (spacing/duration/z-index landed earlier).
- Follow-up fixes preserve Textarea-level Styled layout when validation footers are present, expose multiline accessibility semantics and invalid state, avoid Change events for rejected no-op edits, validate committed text during IME composition, clear validation state on form reset, and verify standard tokens across all built-in themes.

## [0.9.2] - 2026-10-08

### Changed
- The GPUI dependency moves to `fc-gpui` 0.11.2, picking up upstream bug fixes. No source changes were required.

## [0.9.1] - 2026-10-08

### Changed
- The GPUI dependency moves to `fc-gpui` 0.11.1. Upstream replaced the frozen `zed-reqwest` fork with `reqwest` 0.12.28 (dropping the unmaintained `rustls-pemfile`, RUSTSEC-2025-0134) and removed the never-used SOCKS feature, deleting the `tokio-socks` subtree; only `ALL_PROXY=socks5://…` setups are affected, HTTP/HTTPS proxies are not. Following the upstream guidance for `zed-reqwest` consumers, the crate's own HTTP dependency for the `http` feature switches from `zed-reqwest` 0.12.15-zed to `reqwest` 0.12.16 with the same enabled features, so the whole graph now shares a single reqwest instance instead of compiling two HTTP stacks. `SimpleHttpClient` and the `HttpSetup` initialization API are unchanged and no source changes were required; the lockfile shrinks from 836 to 833 packages.

## [0.9.0] - 2026-10-08

### Changed
- **Breaking**: renamed the crate root from `adabraka_ui` to `fc_ui`, dropping the explicit `[lib] name` override that 0.8.x kept for compatibility. The downstream import becomes `use fc_ui::*;`; update mechanically via `s/adabraka_ui/fc_ui/g`. There is no compatibility shim. The published package was already `fc-ui` since 0.8.x and is unchanged. The `authors` metadata moves from "Adabraka Team" to "fc-ui Team".
- The GPUI dependency moves to `fc-gpui` 0.11.0 with zero source changes required for the upgrade itself (APIs in use are unchanged; the crate never used `Animation.oneshot`, `.loop_()`, or `gpui::toast`). The lockfile shrinks from 852 to 836 packages: 0.11 makes the `keyring` (Secret Service) chain opt-in, removing `oo7` and its crypto deps (`aes`, `cbc`, `hmac`, `hkdf`, `pbkdf2`, `md-5`, `num-bigint-dig`, …) from the graph; `flume` 0.11 → 0.12 and `xkbcommon` 0.8 → 0.9 move along with it. `cargo audit` results are unchanged (0 vulnerabilities) and the MSRV stays 1.90 (verified with `cargo +1.90.0 check --all-features --all-targets`). The crate's `default-features = false` pin on `gpui` is what keeps the keyring chain out; do not drop it. fc-gpui 0.11 deprecates `gpui::toast` in favor of this crate's toast component (see the README migration note); note for downstream users: `gpui` 0.11 now also exports an `AnimationRepeat`, which can collide with `fc_ui::prelude::AnimationRepeat` under double glob imports — import one of them explicitly if you use both.
- `AnimationPreset::delay`/`with_delay` and `Transition::delay` now take effect: `to_animation()` applies the delay via fc-gpui 0.11's `Animation::with_delay`, so the value is held (initial state, no frames requested) for the delay before the animation starts, and `StaggerConfig` orchestration works end to end. Previously the fields were documented "Reserved" and silently ignored.
- `AnimationRepeat::Count(n)` (`KeyframeAnimation`) now renders as a finite repeat via `Animation::repeat_n` (a count of 0 plays once), instead of looping forever.
- Stagger entry animations in `FloatingActionButton` (action reveal) and the `AnimatedText`, `TextReveal`, `LayoutTransition`, and `TextHighlight` effects now use the native `Animation::with_delay` instead of stretching the duration and reverse-mapping the eased delta inside the animator. This fixes timing: under the old math an ease-out curve held for only about a third of the declared stagger delay (a declared 100 ms hold actually held ~38 ms), and the post-delay motion was a linear remap of the eased value rather than the easing curve itself. Completion times are unchanged; the declared stagger is now honored exactly.
- `rodio` 0.19 → 0.22 for the `audio` feature. Playback now runs through a `Player` connected to a `MixerDeviceSink`'s mixer instead of a `Sink`/`OutputStream` pair, and files are decoded via `Decoder::try_from(file)`. That last detail matters: the older `Decoder::new(BufReader<File>)` still compiles but reports no duration, which would pin the progress bar and seek target at zero. On macOS the upgrade drops the `coreaudio-sys` → `bindgen` → `libclang` build chain (rodio 0.22 uses `objc2` and `coreaudio-rs` 0.14), and the lockfile no longer carries a second `bindgen` entry. Decoding is unchanged for mp3, wav, flac, and vorbis; `default-features = false` plus explicit `playback`/`flac`/`mp3`/`vorbis`/`wav` keeps the `recording` and `dither` paths out of the graph.
- The default feature set now includes `image-format-png` and `image-format-jpeg`. `Avatar`, `ImageViewer`, `VideoPlayer`, and `FileUpload` render blank for those formats without a decoder, and neither decoder adds a crate to the graph (`png` and `zune-jpeg` already arrive through `resvg`); the two flags cost 3 packages. The remaining `image-format-*` flags stay opt-in. Downstream crates that pin `default-features = false` are unaffected.
- Form submission now receives Enter from single-line `Input` controls while multiline `Textarea` keeps Enter for newline insertion.
- `ToastManager::add_toast` and `add_toast_no_dismiss` return the manager-assigned toast id; `Select` and `Combobox` expose dedicated clear callbacks instead of reporting the removed value as a new selection.
- Data-table numeric sorting and virtual-data resets clear stale index-based row selections; cell-edit blur behavior now matches `use_edit_dialog` documentation.
- Tag input backspace edits the pending text by grapheme before removing the last committed tag, and countdown completion uses the window that rendered the countdown.
- Bar charts now render finite positive and negative values around an explicit zero axis; non-finite values are treated as zero, and stacked charts keep positive and negative accumulations separate.
- The GPUI dependency now uses the published `fc-gpui` 0.10.0 crates.io release, which refreshes the renderer and accessibility stacks (wgpu 30, taffy 0.14, accesskit 0.25) and slims the production dependency graph (`num_cpus`, `backtrace`, and `postage` are no longer in the default build). The uniform and variable virtual lists snap self-computed padding to device pixels, matching the upstream `clamp_scroll_position` behavior, whose formula was verified unchanged between 0.9.2 and 0.10.0.
- Physics-driven scrolling (`ScrollContainer`, virtual lists with `.with_physics(...)`) is now clamped to the real scroll range instead of drifting unbounded past the end; `overscroll` bounce may now transiently engage at both ends, and reaching the content end pulls the position back instead of coasting into a dead zone.
- `InputState` focus handling is wired end to end: `InputEvent::Focus`/`Blur`, focus/blur callbacks, `select_on_focus`, `trim_on_blur` and `validate_on_blur` (the latter two on by default) now actually run on real focus transitions. Blurring an input may therefore trim its content and surface validation messages where it previously did nothing.
- `Input::new(&state)` no longer overwrites the state's placeholder with an empty string; an unset builder placeholder leaves `InputState`'s own placeholder in place.
- Form submission listens to registered single-line input `Enter` events instead of a bare key listener or action bubbling: Enter submits from single-line inputs while multi-line `Textarea` keeps inserting newlines. Enter while focus is on a control with no enter binding no longer submits.
- `Form` no longer depends on Enter action bubbling; registered fields emit the submit path directly, so an input `on_enter` callback and the form submit callback each run once.
- `Sidebar` no longer binds `cmd-b`/`ctrl-b` globally. Applications that relied on the global binding should bind `ToggleSidebar` themselves.
- Data tables clear the row selection when sorting or replacing data (selection was index-based and drifted onto the wrong rows), and sort numeric-looking strings numerically. `use_edit_dialog` now defaults to `false` (blur saves the edit) and its documentation matches the implemented behavior; the name is retained for API compatibility.
- Data tables expose window-aware `set_data_with_window` and `virtual_reset_with_window` variants so programmatic data replacement can notify selection observers after stale index-based selections are cleared.
- Slider, range slider, audio/video player progress and volume tracks, and the crop area now reset their drag states on mouse-up outside the element, and slider/range slider support arrow-key/Home/End adjustment when focused. Checkbox and toggle respond to Space only, per ARIA.
- `ToastManager` assigns toast ids internally (a caller-supplied id is overwritten). `split_pane` emits a final `Resized` event when a drag ends. `ImageViewerState` mutators (`set_images`, `next`, `prev`, `zoom_in`, `zoom_out`, `reset_zoom`, `set_zoom`, `toggle_thumbnails`, `go_to`) take `&mut Context<Self>` and notify observers; the viewer only grabs focus once when it opens.
- Video player fullscreen goes through the window's `toggle_fullscreen`, and control-bar auto-hide runs on an internal timer. Audio player `stop()` pauses and seeks to the start so playback can resume; seeking the progress bar calls the audio backend.
- Video player auto-hide tasks are armed by interaction and invalidated by later interaction or pause/stop, rather than polling permanently every 100ms.
- Overlays that open now move focus into the overlay and restore the previously focused element on close (`Dialog`, `AlertDialog`, `Sheet`); `AlertDialog` and `Sheet` respond to Escape. Several decorative effect and animation identifiers are now per-instance, so multiple instances on one screen no longer share animation state.
- Text input `max_length`/character counting is character-based rather than byte-based, matching the validation messages.
- `just test` (and its CI mirror `just test-ci`) now runs `cargo test --all-features`, so the feature-gated `editor`, `markdown`, `html-render`, `audio`, and `qrcode` suites are actually executed; a default-feature `cargo test` silently skipped ~35 tests. The CI job named "test" is now the full suite instead of relying on the capability-contract job's lib-only run.
- `just run-example <name>` forwards extra arguments to cargo, so feature-gated examples are runnable: `just run-example editor_demo --features editor,editor-languages`.
- Theme documentation no longer claims "automatic light/dark mode support": all 18 presets are installed explicitly via `theme::install_theme` and the library does not track the system appearance. The README theme list now covers all 18 presets instead of only light/dark.

### Fixed
- Markdown parsing (`pulldown-cmark` 0.13.3 → 0.13.4) no longer panics on a compact list item that looks like a link reference (a tight-paragraph case, reachable through ordinary lists, not only the extensions this crate enables). The requirement was already `^0.13`; only the lockfile moved.
- Editor: `min_lines`/`max_lines` and line-based horizontal wheel scrolling used a hardcoded 20px line height, so an editor resized via `set_font_size` (which sets `line_height = size * 1.5`) computed the wrong height and scroll step.
- `SvgRenderer`'s path parser treated unsupported commands (`A`, `S`, `T`) as unknown characters and nibbled through their arguments one character at a time, silently swallowing the command that followed them too; unsupported commands now skip their arguments cleanly and the next command still parses.
- `Input`/`Textarea` caret and selection quads were hardcoded blue (`0x0066ff`/`0x3311ff30`) and ignored the theme; they now use `theme.tokens.primary` (`opacity(0.25)` for the selection) like `MentionInput`, `InlineEdit`, and `Editor` already did.
- Editor: cursor movement stays on UTF-8 character boundaries (left/right arrows no longer panic on CJK text and Enter/typing after moving through CJK is safe), stale search matches can no longer panic replace-current/replace-all, and paste clears the IME marked range.
- Text input: the IME `new_selected_range` mapping no longer targets the wrong byte offset (fixed in input, textarea, mention input, and inline edit); `MentionInput` tracks IME marked text properly so composing CJK text replaces instead of appending; disabled inputs ignore IME edits; mention triggers work for multi-byte characters; `TextField` no longer slices UTF-16 ranges as byte offsets.
- `Alert` success/warning/error default icons referenced non-existent asset names (`check-circle` etc.) and rendered blank; corrected to the bundled `circle-check`/`triangle-alert`/`circle-alert` assets, along with the same wrong names in `Timeline`, `Toast`, `NotificationCenter`, and demos.
- `ColorPicker` treated hue degrees as GPUI's 0..1 turns, so most default swatches rendered red and HEX/RGB readouts were wrong; hue is now handled consistently in turns with ground-truth color tests.
- `DatePicker`'s "today" was hardcoded to 2025-01-23 and `disable_weekends()` was a no-op; both now work.
- `ToggleGroup` multiple mode never fired `on_multiple_change`; `Rating` with `allows_half` could not select full stars by mouse; `Slider`/`RangeSlider` `set_min`/`set_max` could panic on inverted bounds; `Select`/`Combobox` clear buttons reopened the dropdown and skipped the change callback, and their search fields rejected spaces and multi-byte input (now uses `key_char`).
- `DropZone`'s `on_drop` callback was never invoked; `TagInput` had no working text input path; `Carousel` auto-play spawned a new timer per render; `SortableList` left items stuck semi-transparent when a drag ended outside the list.
- Overlays: `Sheet`/`CommandPalette`/`ContextMenu` closed when clicking inside their panels; `Popover` leaked a window subscription per opening; `ContextMenu` ignored item icons; `Tooltip`'s right placement anchored to the wrong corner; `Dialog`'s `on_close` ran during render.
- Navigation: non-ASCII labels panicked the tree filter highlight (byte offsets used as char indices); `Dock` magnification compared mixed coordinate systems and never engaged; `SegmentedNav`'s sliding indicator was a no-op identity; `ViewRouter` and drawer timers raced on rapid transitions; `MenuBar` never rendered its dropdown; `Pagination` mishandled out-of-range current pages.
- Data: `Table` panicked when a row had more cells than columns; dragging a column-resize handle also re-sorted the column; `Countdown`'s `on_complete` fired on every render after completion; bar/heatmap charts now guard non-finite values; pie/donut legend percentages sum to 100.
- Content: nested HTML lists duplicated their text, nested Markdown lists lost their structure and inline images escaped their paragraph, and HTML inline whitespace is collapsed.
- Motion: the `spring` easing curve started at 1.0 instead of 0.0; overshoot easings are no longer clamped to 0..1; `ContentTransition` can replay (pass `.key(...)`); `Transition` default ids are unique per call site; gesture long-press no longer emits a trailing tap; scroll physics decay is frame-rate independent.
- Effects: `MagneticButton`/`TiltCard`/`Spotlight` used window-absolute coordinates and threw content off screen — they now position relative to the element; `Confetti` stacked tick loops on repeat bursts; `Meteors` ran ~6x slower than designed; several zero-division hangs and NaN layout inputs are clamped.
- Media: `SvgRenderer` drew all curve commands incorrectly (cubic commands went through the quadratic path with parameters swapped); `FileUpload`'s drop zone actually accepts dragged files and single-selection mode replaces instead of appending; audio time display rolls over into hours.
- Layout: `Justify::Evenly` silently degraded to space-around instead of real space-evenly; `Grid`'s last row no longer stretches cells; foundation: `install_theme` now repaints windows, font registration failures warn instead of panicking, and the `z_sticky`/`z_dropdown` token order is corrected.

### Added
- `SvgRenderer` now understands relative path commands (`m l h v c q z`), resolving them against the current point while parsing; after a close, the current point returns to the start of the subpath, so the `z m…` continuation emitted by SVG optimizers lands where the spec says it does.
- `input_state::wire_actions` and `textarea_state::wire_actions` (exported from the prelude as `wire_input_actions` / `wire_textarea_actions`): wire a bare `InputState`/`TextareaState` into a fully custom container with the same key context, focus/scroll tracking, and complete keyboard action set (20 input / 25 textarea actions, including word navigation) that the `Input`/`Textarea` shells use. Previously a self-drawn container had to hand-copy that wiring or every editing key except plain typing was silently dead. The components themselves now route through the same helper, so custom shells cannot drift from the built-in wiring.
- `InputState` builders `value`, `disabled`, `select_on_focus`, and `trim_on_blur`, and `TextareaState` builders `value`, `placeholder`, and `disabled`, replacing direct public-field assignment at construction time.
- `HotkeyInput` gains the `HotkeyInputSize` size variant (`Sm` 32px chip / `Md` 40px, the previous fixed size), a `clearable(bool)` option to hide the built-in clear button (default shown), and `recording_text(...)` to replace the hardcoded "Press a key..." recording placeholder (e.g. for i18n).

### Security
- `Html` rendering (`html-render`) now rejects input longer than 4 MiB or nested deeper than 4096 elements. html5ever's tree builder grows quadratically with nesting depth and imposes no cap of its own, so a few hundred KB of nested markup could occupy the UI thread for seconds to minutes ([servo/html5ever#788](https://github.com/servo/html5ever/issues/788)). The guard is a linear pre-scan that costs ~12 ms on a 1 MiB pathological input; refused input renders as empty and logs to stderr. Self-closing slashes on non-void elements count as nesting, since html5ever ignores them per HTML5 — a `<div/>` chain cannot evade the depth cap.
- Upgraded `anyhow` 1.0.102 → 1.0.104 (RUSTSEC-2026-0190), `event-listener` 5.4.1 → 5.4.2 (RUSTSEC-2026-0221), and `memmap2` 0.9.10 → 0.9.11 (RUSTSEC-2026-0186). All three are unsoundness advisories in APIs this crate does not reach; `cargo audit --deny unsound` is now clean and runs in CI. The lockfile also resolves `prettyplease` to 0.3.0 alongside that update: `bindgen` accepts `syn >=2, <4`, so resolving to `syn` 3 while `prettyplease` 0.2 still links `syn` 2 broke the build with a trait-mismatch error inside `bindgen`.

### Deprecated
- `TextField` (use `Input`), the legacy `VirtualList` in `capabilities::scroll::variable_virtual_list` (use `uniform_virtual_list`), the crate-local `Spring` (use GPUI's `SpringAnimation`/`with_spring`), `Button::tooltip` (wrap with `overlays::tooltip`), `Label::for_id`, the `icon_button()` free function (use `IconButton`), and `ScrollContainer::no_auto_size()` (no-op).

### Removed
- `capabilities::controls::text_field` (`TextField`, `TextFieldState`, `TextFieldSize`) — deprecated as incomplete and never constructed anywhere in the crate; use `Input` instead.
- `capabilities::scroll::variable_virtual_list` — every public item was deprecated and it had no callers. The `fc_ui::navigation::virtual_list` path is kept and now aliases `uniform_virtual_list`, but `VirtualList`/`v_virtual_list` and the module path itself are gone.
- The editor's internal `VerticalScrollbar`, which carried `#[allow(dead_code)]` because only `HorizontalScrollbar` was ever constructed.

## [0.8.1] - 2026-09-05

### Added
- Re-exported GPUI 0.9's `container_query` element constructor and its `ContainerQuery` element type from `gpui_ext` (and therefore the prelude), so size-aware subtrees can be built without depending on `gpui` directly.
- Re-exported GPUI 0.9's analytic spring API from `gpui_ext`: `SpringConfig`, `SpringState`, `SpringAnimation`, `SpringPlayback`, `SpringTarget`, `AnimationPhase`, `Interpolate`, and `sampled_easing`. These make the already re-exported `AnimationExt::with_spring` usable and let `sampled_easing` feed `Animation::with_easing`.
- Re-exported GPUI 0.9's `QuitMode` from `gpui_ext`, which the already re-exported `App::set_quit_mode` and `Application::with_quit_mode` require.

### Changed
- Renamed the published package from `adabraka-ui` to `fc-ui`. The crate root stays `adabraka_ui` via an explicit `[lib] name`, so `use adabraka_ui::*;` is unchanged. `repository` and `homepage` now point at `https://github.com/freefcw/fc-ui` (the GitHub repository was renamed from `freefcw/adabraka-ui`, which still redirects) and `documentation` points at `https://docs.rs/fc-ui`. The crates.io package named `adabraka-ui` remains the unrelated upstream Augani 0.3.9 release line.
- Renamed the GPUI dependency from `adabraka-gpui` to `fc-gpui`, now resolved from crates.io as `fc-gpui` 0.9.0 rather than a git revision pin. The import name stays `gpui`.
- Updated the `adabraka-gpui` dependency baseline from v0.8.1 (`63fb8d8`) to the 0.9 development line at `237df3455c9ce10d4fc04b7cac4b9650ca27ad97`, which also moves the layout engine to Taffy 0.13.
- Raised `rust-version` from 1.85 to 1.90, the floor that fc-gpui 0.9 and its dependency tree (`ordered-float` 5.5, `cosmic-text` 0.19) actually require. The `fc-ui` 0.8.0 release declared 1.97.1, which only mirrored fc-gpui's contributor `rust-toolchain.toml` pin rather than a real consumer requirement; building against crates.io `fc-gpui` 0.9.0 on rustc 1.90.0 was verified on 2026-09-05. Contributor tooling may still pin a newer toolchain. The crate itself still uses edition 2021.

### Migration Notes
- Downstream crates should depend on `fc-ui` instead of `adabraka-ui` and on `gpui = { package = "fc-gpui", version = "0.9.2" }` instead of `adabraka-gpui`. No `use` statements change, since both crate roots keep their previous names.
- `Window::blur` and `Window::disable_focus` now take `&mut App` in GPUI 0.9, so blurring also clears pending keystrokes and keybinding-indicator observers. Applications calling these directly must pass the app context, for example `window.blur(cx)`.
- GPUI 0.9 removed `App::set_keep_alive_without_windows`. Applications that kept themselves alive without windows should use `App::set_quit_mode` or `Application::with_quit_mode` with `QuitMode::Explicit` (previously `true`) or `QuitMode::LastWindowClosed` (previously `false`). On macOS, `QuitMode::Default` now keeps the app alive after the last window closes.
- `GpuResourceBudget` gained a required `instance_buffer_max_size` field, so struct literals that listed only the atlas and initial instance-buffer sizes no longer compile. Use `GpuResourceBudget::new(atlas, initial)` or add `..GpuResourceBudget::default()`.
- GPUI 0.9 dropped its pass-through dependency-name Cargo features. This crate already forwards only semantic GPUI features (`accessibility`, `font-kit`, `wayland`, `x11`, `windows-manifest`, `image-format-*`, `image-rayon`), so no feature flags change here.
- The crate-local `Spring` type in `adabraka_ui::spring` is unchanged and is still what the prelude's `Spring` refers to. GPUI's `SpringConfig` / `SpringAnimation` are a separate analytic API re-exported alongside it; the built-in components continue to animate with the crate's own springs.
- `Responsive` and the `responsive_*` helpers are unchanged. `container_query` is offered as an additional element-level option and does not replace breakpoint-based responsiveness.

## [0.8.0] - 2026-07-28

### Added
- Added `HttpSetup` and `try_init_with` so applications can explicitly install the built-in HTTP client, provide a user agent, or preserve GPUI's current client.
- Added crate-owned `InitError` and `HttpInitError` types for diagnosable initialization failures without exposing the HTTP backend in public signatures.
- Added the default `accessibility` Cargo feature and integration-tested AccessKit semantics for Button, Checkbox, Select, Input, and Dialog.
- Added explicit Select expand/collapse/select accessibility actions, list/option semantics, and readable labels for icon-only dialog controls.
- Added macOS and Windows real-renderer smoke coverage for a core form and a Popover containing Select.

### Changed
- `adabraka_ui::init(cx)` now leaves GPUI's application-wide HTTP client unchanged instead of replacing it.
- The built-in client's default user agent now uses the current crate version.
- Updated the dependency baseline to the official `adabraka-gpui` v0.8.1 release.
- The default feature set now includes `accessibility`; use `default-features = false` to opt out of native accessibility adapters.
- `Dialog::header`, `child`, `children`, and `footer` now take render builders so their elements are recreated on every redraw.

### Fixed
- Password inputs now enable masking when they first transition to the password type, while preserving later user-driven visibility toggles.
- Loading buttons are now reported as unavailable to assistive technology.
- Unselected Select controls now expose placeholder text without reporting it as a selected value.
- Dedicated visual-smoke CI jobs now fail instead of silently skipping when a real renderer is unavailable.
- Dialog close handlers now run exactly once after dismissal, even across later redraws.
- Dialog header, body, and footer content now remain rendered and accessible after focus or animation redraws.

### Migration Notes
- Applications that relied on `adabraka_ui::init(cx)` to install the built-in client must use `try_init_with(cx, HttpSetup::Default)` or call `init_http(cx)` explicitly.
- Use `try_init_with(cx, HttpSetup::UserAgent(...))` for a custom user agent. A second explicit root initialization now returns `InitError::AlreadyInitialized` instead of silently ignoring the requested policy.
- Wrap Dialog slot content in a render builder, for example `.child(|_, _| div().child("Content"))` and `.footer(|_, _| Button::new("save", "Save"))`.

## 0.7.0 - 2026-07-22

### Changed
- `use_theme` now requires an `&App`/GPUI context and stores themes per application instead of in process-global state.
- The crate version is now `0.7.0` to reflect this public API change and the shared rich-text callback representation.
- Variable virtual-list extents are snapshotted once at construction; non-finite and negative extents are treated as zero.

### Fixed
- Replaced render-time detached input subscriptions with one state-owned subscription for Input, Textarea, MentionInput, and OTPInput.
- Prevented stale Editor parse results from landing after content, language, or file changes.
- Made OTP digit-count configuration preserve focus-handle invariants, including repeated shrinking and growing within the construction capacity.
- Made `InputState::set_value` replace existing content instead of inserting at the current selection.
- Routed Markdown and HTML links through custom handlers when provided.
- Made keyframe and chart range APIs robust to non-finite or degenerate numeric inputs, ignoring invalid chart points and defaulting an entirely invalid data set.
- Made root and component initialization complete, per-App, and idempotent.
- Centralized shared UTF-8/UTF-16 offset conversion logic used by text editing components.

### Migration Notes
- Replace `use_theme()` with `use_theme(cx)` at render sites.
- `LinkClickHandler` is shared with `Rc`; construct custom handlers through the Markdown/HTML builder APIs where possible.

## 0.6.0 - 2026-05-10

This release focuses on **shrinking the default binary footprint** and **modernizing
the dependency stack**, while keeping the out-of-the-box runtime behavior unchanged.

### Added
- **Font feature flags** ([`bundled-fonts`], [`bundled-fonts-inter`],
  [`bundled-fonts-inter-minimal`], [`bundled-fonts-mono`], [`bundled-fonts-mono-full`],
  plus per-weight flags `font-inter-regular` / `font-inter-medium` /
  `font-inter-semibold` / `font-inter-bold` / `font-mono-regular` / `font-mono-bold`).
  Downstream crates can now embed only the font weights they actually use, or fully
  disable bundled fonts (~2.1 MB) and register their own.
- **`editor` and `qrcode` Cargo features** that gate the editor stack
  (`ropey`, `tree-sitter*`) and QR rendering (`qrcode`) as opt-in dependencies.
  `editor-languages` now depends on `editor`.
- **Pass-through image-decoder features** (`image-format-*`,
  `image-default-formats`, `image-rayon`) so downstream apps can pick only the
  image decoders they need.

### Changed
- **Default features**: `default = ["http", "bundled-fonts"]` (was `["http"]`).
  Apps using the default feature set get the same fonts as before, but apps that
  build with `default-features = false` will no longer embed fonts unless they opt
  in via a `bundled-fonts*` flag.
- **HTTP backend** switched from `isahc` to `zed-reqwest`. `SimpleHttpClient` is
  now built on `reqwest::blocking` driven through `smol::unblock`.
- **GPUI default features disabled**: `adabraka-ui` no longer pulls in
  `adabraka-gpui`'s default image formats. Only platform-required features stay on.
- Replaced direct `once_cell` usage with `std::sync::{OnceLock, LazyLock}`.
- Bumped `adabraka-gpui` and refreshed `Cargo.lock` accordingly.

### Fixed
- Silenced spurious `feature` and platform `cfg` warnings.
- Updated docs to align with `adabraka-gpui 0.6` version references.

### Migration Notes
- If you build with `default-features = false` **and** rely on bundled Inter /
  JetBrains Mono fonts, add a feature flag explicitly, e.g.
  `features = ["http", "bundled-fonts"]` (or a smaller subset such as
  `bundled-fonts-inter-minimal`). Otherwise either register your own fonts via
  `cx.text_system().add_fonts(...)` and override the theme's `font_family` /
  `font_mono` tokens, or accept system-font fallback.
- If you used the editor or QR components, enable the new `editor` /
  `editor-languages` / `qrcode` features in your `Cargo.toml`.
- If you decoded specific image formats through this crate, enable the matching
  `image-format-*` (or `image-default-formats`) feature.

## 0.5.0 - 2026-04-20

### Changed
- Updated the repository package version to `0.5.0`
- Aligned the current branch with `adabraka-gpui v0.6.0`
- Kept the documented installation flow on `git` dependencies so it matches the repository state before the next crates.io release
- Refreshed README and docs site version references to remove stale `0.3.x` instructions

## [0.3.4] - 2026-02-18

### Fixed
- docs.rs build failure: gated `Arc` import behind `#[cfg(feature = "audio")]` in `audio_player.rs`
- Added `[package.metadata.docs.rs]` with `all-features = true` for reliable documentation builds

## [0.3.3] - 2026-02-18

### Fixed
- Editor: use char indices for rope insert/remove operations, fixing cursor drift and incorrect text placement in files with multi-byte UTF-8 characters

## [0.3.2] - 2026-02-17

### Fixed
- Suppress all compiler warnings across charts and components

## [0.3.1] - 2026-02-16

### Fixed
- Editor cursor positioning with horizontal scroll offset
- Editor UTF-8 backspace/delete handling

## [0.3.0] - 2026-02-06

### Added - Major Release: crates.io Publishing & GPUI Fork Enhancements

#### Published to crates.io
- All 12 adabraka-gpui ecosystem crates published under `adabraka_*` namespace
- adabraka-ui v0.3.0 published - `cargo add adabraka-ui` now works with no git deps
- Proper Zed attribution in all crate descriptions

#### GPUI Fork Enhancements (adabraka-gpui v0.3.0)
- **Inset shadows**: `BoxShadow.inset` field supported across Metal, WGSL, HLSL shader backends
- **Letter spacing**: `TextStyle.letter_spacing` with `tracking_tight()`, `tracking_wide()` convenience methods
- **Animation cancellation**: `AnimationHandle` and `with_cancellable_animation()` for interruptible animations
- **Squircle corners**: `continuous_corners` on `Styled` for iOS-style superellipse corners
- **Text shadow**: `TextShadow` struct with `text_shadow_sm/md/lg()` presets

#### New Components
- **Form** (`form.rs`) - Declarative form builder with validation, field groups, submit
- **InfiniteScroll** (`infinite_scroll.rs`) - Auto-loading paginated data on scroll
- **SortableList** (`sortable_list.rs`) - Drag-to-reorder list with smooth animations
- **DataGrid** (`data_grid.rs`) - Spreadsheet-style grid with inline editing, sorting, column resize
- **Animation Builder** (`animate.rs`) - Preset animations, keyframes, stagger, transitions

#### Animation & Polish System (v2)
- Exit animations for all overlay components (dismissing state + timer pattern)
- Input shake on validation failure (`trigger_shake()` on InputState)
- Ripple effect on Button and IconButton (`.ripple(true)`)
- 30+ easing functions: cubic-bezier, steps, elastic, back, circ, expo, quint
- Spring physics engine (`spring.rs`)
- Gesture recognizers (`gestures.rs`) - swipe, pinch, long-press
- Content transitions (`content_transition.rs`) - animated content swapping
- Responsive utilities (`responsive.rs`) - breakpoint-aware layouts
- Animation coordinator (`animation_coordinator.rs`) - multi-element orchestration
- ScrollPhysics integration with momentum scrolling in layout.rs + virtual_list.rs
- Smooth scroll-to: `scroll_to_y_animated`, `scroll_to_x_animated`
- Elevation shadows, inset shadows, layered gradients in theme tokens

#### Developer Experience
- GPUI re-exports via `gpui_ext.rs`
- `StyledExt` trait: `.center()`, `.stack()`, `.row()`, `.glass()`, `.elevated()`, `.ring()`
- Spacing, duration, z-index tokens on all 18 themes
- Expanded prelude with 15+ additional exports
- Init fixes for Sheet and AlertDialog components

### Changed
- **BREAKING**: GPUI dependency changed from `gpui` to `adabraka-gpui` (fork with enhancements)
- Version bumped from 0.2.4 to 0.3.0 to reflect ecosystem publishing
- Component count increased from 80+ to 85+

## [0.2.4] - 2026-01-15

### Added
- AudioPlayer component with real audio playback via rodio
- VideoPlayer component with flexible video backend integration
- Rating component with half-star support
- Sparkline component (Line, Bar, Area variants)
- MentionInput component with @mention dropdown
- MasonryGrid layout component
- Countdown timer component
- Optional `audio` feature flag for real audio playback

## [0.2.3] - 2025-11-13

### Added
- Vertical slider orientation support
  - New `SliderAxis` enum with `Horizontal` and `Vertical` variants
  - `.vertical()` and `.horizontal()` builder methods
  - Separate rendering logic for horizontal and vertical orientations
  - Vertical sliders grow from bottom to top (0% at bottom, 100% at top)
  - Adaptive thumb shape: horizontal oval for horizontal sliders, vertical oval for vertical sliders
  - `update_from_position_vertical()` method for proper vertical drag handling

### Fixed
- Slider thumb vertical centering
  - Container height now matches thumb height for proper alignment
  - Thumb positioned at `top: 0` instead of calculated offset
  - Track perfectly centered within container using flex layout
  - Thumb now sits centered on the track line instead of above it

### Improved
- Slider component architecture with separate `render_horizontal()` and `render_vertical()` methods
- Cleaner positioning logic using container dimensions matching thumb dimensions
- Better visual consistency across all slider sizes (Sm, Md, Lg)

### Examples
- Updated `slider_styled_demo.rs` with 10 comprehensive examples
  - 7 horizontal slider variations demonstrating sizes, styling, and features
  - 3 vertical slider examples showcasing the new orientation support
  - All examples fully interactive with drag support and onChange handlers

## [0.2.2] - 2025-10-28

### Added
- Tab/Shift-Tab keyboard navigation between form inputs
  - Implemented `tab()` and `shift_tab()` handlers in InputState
  - Proper FocusHandle configuration with `.tab_index(0).tab_stop(true)`
  - Window-level focus navigation using `window.focus_next()` and `window.focus_prev()`
- Comprehensive ROADMAP.md with 90+ component inventory
  - Complete component categorization and status tracking
  - Phase-based development plan with desktop integration features
  - Prioritized quick wins and improvements

### Fixed
- Password input eye icon toggle functionality
  - Icon now properly toggles between "eye" and "eye-off"
  - Password masking correctly switches between bullets (••••) and actual text
  - Immediate UI updates with `window.refresh()` after state changes
  - Fixed state reading to use dynamic `input_state.masked` value

### Improved
- Code quality improvements with removal of 13 unnecessary inline comments across 6 files
  - Removed comments from: color_picker.rs, input_state.rs, input.rs, text.rs, lib.rs, transitions.rs
  - Cleaner, more production-ready codebase

### Examples
- Added `password_test.rs` - Demonstrates password toggle functionality with clear instructions

## [0.2.1] - 2025-10-23

### Added - 🎉 Three New Production-Ready Components!

#### ColorPicker Component 🎨
- Full-featured color picker with HSL, RGB, and HEX mode switching
- Recent colors history (stores last 10 colors automatically)
- Custom color swatches support
- Optional alpha/opacity slider
- Copy to clipboard functionality (HEX format)
- Popover-based clean UI integration
- Immediate UI updates with `cx.notify()`

#### DatePicker Component 📅
- Single date and date range selection modes
- Visual range highlighting with colored backgrounds
  - Range endpoints: bold primary color
  - Range middle dates: light background (15% opacity)
- Disabled dates with greyed-out visual styling
- Weekend disabling helper method (`disable_weekends()`)
- Auto-close popover after selection
- Multiple date formats (ISO, US, EU, custom)
- Locale support for internationalization
- Month navigation with year selection
- Today button for quick selection
- Immediate UI updates without mouse movement

#### Combobox Component 🔍
- Single and multi-select modes
- Real-time search/filter with immediate updates
- Full keyboard navigation (arrow keys, Enter, Escape)
- Custom display and search functions
- Clear selection button
- Badge display for multi-select items
- Popover-based dropdown UI
- Empty state handling
- Disabled state support

#### Calendar Component Enhancements
- Added `DateRange` support with visual styling
- Disabled dates checker function (`is_date_disabled`)
- Range endpoints with bold styling
- Range middle dates with light background
- Improved date selection feedback

### Changed
- Updated component count from 70+ to 73+
- Updated examples count from 50+ to 53+
- Enhanced Calendar component with range selection capabilities

### Fixed
- Fixed all compiler warnings (unused fields, variables, methods)
- Removed unused `is_open` field from ColorPickerState
- Fixed GPUI state lifecycle issues using proper `Entity<T>` pattern
- Proper `DismissEvent` emission for popover closing
- Added `cx.notify()` calls throughout for immediate UI updates

### Improved
- Zero compiler warnings - completely clean build
- Immediate UI updates across all new components (no mouse movement required)
- Comprehensive documentation with code examples for all new components
- Updated README with detailed component documentation
- Updated GitHub Pages with new component listings
- Professional visual styling with theme integration
- Full keyboard navigation support for all new components

### Examples
- Added `color_picker_demo.rs` - Demonstrates all ColorPicker features
- Added `date_picker_demo.rs` - Shows single date and range selection
- Added `combobox_demo.rs` - Illustrates search and multi-select

## [0.2.0] - 2025-10-23

### Added - 🎉 MAJOR RELEASE: 100% Styled Trait Coverage!

#### Icon System Enhancements
- **Icon Phase 1**: Consolidated IconSource module across all components
- **Icon Phase 2**: Added IconSize enum with named sizes (XSmall, Small, Medium, Large, Custom)
- Added rotation support for Icon component using Transformation API
- Improved icon path detection with separator-first logic
- Added comprehensive unit tests for IconSource

#### Component Enhancements
- **Text Component**: Fixed italic and strikethrough rendering using HighlightStyle API
- **Button Component**: Improved API with better ID parameter handling
- **Checkbox Component**: Replaced emoji icons with customizable Icon components
- **Calendar Component**: Added full internationalization (i18n) support with CalendarLocale
  - Built-in locales: English, French, Spanish, German, Portuguese, Italian
  - Support for custom locales

#### Styled Trait Implementation - **ALL 54 COMPONENTS!**
- **Components (14)**: Button, Input, Checkbox, IconButton, Label, Radio, Toggle, Textarea, Avatar, Progress, Slider, Separator, SearchInput, Select
- **Display (6)**: Card, Badge, Accordion, Table, DataTable, Collapsible
- **Navigation (9)**: Menu, Tabs, Toolbar, Sidebar, Breadcrumbs, NavigationMenu, StatusBar, Tree, AppMenu
- **Overlays (11)**: Dialog, Sheet, AlertDialog, Toast, BottomSheet, CommandPalette, ContextMenu, HoverCard, Popover, PopoverMenu, Tooltip
- **Advanced (9)**: TextField, Pagination, ToggleGroup, KeyboardShortcuts, Calendar, Resizable, Editor, Draggable, DropZone

#### 54 New Styled Demos
Created comprehensive styled demonstration examples for every component showing full customization capabilities

### Changed
- **BREAKING**: Icon component now returns AnyElement instead of Div for non-clickable icons (performance improvement)
- All components now support full GPUI styling methods via Styled trait
- User styles now properly override component defaults using `.refine()` pattern
- Removed 3,274 inline comments for cleaner, production-ready code

### Fixed
- Fixed Editor component `.when()` pattern to `.map()` for style application
- Fixed DropZone naming conflict by renaming internal `style` field to `drop_style`
- Fixed Button API usage across 21 example files
- Fixed various component compilation errors and import issues
- Fixed sidebar_demo and menu_demo import paths

### Improved
- **shadcn Philosophy Alignment**: All components now follow "good defaults with complete user control"
- Every component supports customization: `.bg()`, `.border_2()`, `.rounded_lg()`, `.p_4()`, `.shadow_lg()`, and hundreds more
- Added SHADCN_DESIGN_PHILOSOPHY.md documenting design principles
- Better developer experience with consistent Styled trait API across all components
- Production-ready code quality with clean, documented implementations

## [0.1.1] - 2025-10-22

### Changed
- **BREAKING**: Icons are no longer bundled with the library (reduces package size by 95%)
- Added configurable icon path system with `set_icon_base_path()` function
- Users must now provide their own icon assets (see README for setup instructions)

### Fixed
- Fixed 20+ examples with incorrect API usage
- Fixed `scroll` module imports (changed to `scrollable`)
- Fixed VStack compatibility with scrollable_vertical
- Fixed Menu and MenuItem API usage
- Fixed toolbar click handlers to use `on_mouse_down`
- Removed 3 broken test examples

### Improved
- Removed unnecessary inline comments for cleaner, production-ready code
- Added comprehensive icon setup documentation in README
- All 53 working examples now compile successfully
- Updated examples with proper AssetSource configuration

## [0.1.0] - 2025-10-21

### Added
- Initial release of adabraka-ui
- 70+ UI components organized into categories:
  - Core components (Button, Input, Checkbox, Toggle, Select, Slider, etc.)
  - Display components (Card, Badge, Table, DataTable, Accordion)
  - Navigation components (Tabs, Breadcrumbs, Tree, Sidebar, Menu, Toolbar, StatusBar)
  - Overlay components (Dialog, Popover, Toast, CommandPalette, Sheet, etc.)
  - Advanced components (Editor, Scrollable, Resizable, DragDrop, Progress)
- Complete theme system with light and dark modes
- Semantic color tokens inspired by shadcn/ui
- Professional animation system with cubic-bezier easing and spring physics
- Typography system with semantic text variants
- Code editor with syntax highlighting support
- Virtual scrolling for large datasets
- Full keyboard navigation and accessibility support
- Comprehensive documentation and examples

### Features
- Builder pattern API for ergonomic component construction
- Entity-based state management for complex components
- Type-safe APIs with compile-time guarantees
- Performance-optimized for GPUI's retained-mode rendering
- Consistent styling across all components
- Platform-aware UI elements
- Responsive layout utilities (VStack, HStack, Grid)

[Unreleased]: https://github.com/freefcw/fc-ui/compare/v0.10.0...HEAD
[0.10.0]: https://github.com/freefcw/fc-ui/compare/v0.9.7...v0.10.0
[0.9.7]: https://github.com/freefcw/fc-ui/compare/v0.9.6...v0.9.7
[0.9.6]: https://github.com/freefcw/fc-ui/compare/v0.9.5...v0.9.6
[0.9.1]: https://github.com/freefcw/fc-ui/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/freefcw/fc-ui/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/freefcw/fc-ui/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/freefcw/fc-ui/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/freefcw/fc-ui/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/freefcw/fc-ui/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/freefcw/fc-ui/compare/v0.3.4...v0.5.0
[0.3.4]: https://github.com/Augani/adabraka-ui/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/Augani/adabraka-ui/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/Augani/adabraka-ui/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/Augani/adabraka-ui/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/Augani/adabraka-ui/releases/tag/v0.3.0
[0.2.4]: https://github.com/Augani/adabraka-ui/releases/tag/v0.2.4
[0.2.3]: https://github.com/Augani/adabraka-ui/releases/tag/v0.2.3
[0.2.2]: https://github.com/Augani/adabraka-ui/releases/tag/v0.2.2
[0.2.1]: https://github.com/Augani/adabraka-ui/releases/tag/v0.2.1
[0.2.0]: https://github.com/Augani/adabraka-ui/releases/tag/v0.2.0
[0.1.1]: https://github.com/Augani/adabraka-ui/releases/tag/v0.1.1
[0.1.0]: https://github.com/Augani/adabraka-ui/releases/tag/v0.1.0
