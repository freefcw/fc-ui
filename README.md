# fc-ui

[![Crates.io](https://img.shields.io/crates/v/fc-ui.svg)](https://crates.io/crates/fc-ui)
[![Downloads](https://img.shields.io/crates/d/fc-ui.svg)](https://crates.io/crates/fc-ui)
[![Documentation](https://docs.rs/fc-ui/badge.svg)](https://docs.rs/fc-ui)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.90%2B-orange.svg)](https://www.rust-lang.org/)
[![GitHub Stars](https://img.shields.io/github/stars/freefcw/fc-ui?style=social)](https://github.com/freefcw/fc-ui)

A comprehensive, professional UI component library built on [fc-gpui](https://github.com/freefcw/fc-gpui), a GPU-accelerated UI framework forked from [Zed's GPUI](https://github.com/zed-industries/zed). Inspired by [shadcn/ui](https://ui.shadcn.com/), fc-ui provides 85+ polished components for building beautiful desktop applications in Rust.

**[📖 Documentation](https://freefcw.github.io/fc-ui/)** · **[🚀 Getting Started](#-installation)** · **[📦 Components](#components)** · **[💡 Examples](#examples)**

## ✨ Features

- 🎨 **Complete Theme System** - Built-in light/dark themes with semantic color tokens
- 🧩 **85+ Components** - Comprehensive library covering all UI needs from buttons to data tables
- 📱 **Responsive Layout** - Flexible layout utilities (VStack, HStack, Grid)
- 🎭 **Professional Animations** - Smooth transitions with cubic-bezier easing and spring physics
- ✍️ **Typography System** - Built-in Text component with semantic variants
- 💻 **Code Editor** - Multi-line editor with syntax highlighting and full keyboard support
- ♿ **Accessibility** - Keyboard support across controls, with tested AccessKit semantics for core form components
- 🎯 **Type-Safe** - Leverages Rust's type system for compile-time guarantees
- 🚀 **High Performance** - Optimized for GPUI's retained-mode rendering with virtual scrolling
- 📚 **Well Documented** - Extensive examples and comprehensive API documentation

## 🎬 Showcase

See fc-ui in action in real applications:

### Desktop Music Player
![Music Player App](docs/assets/images/music-player.png)

A beautiful desktop music player with offline playing capabilities. Features smooth animations, responsive UI, and a polished user experience built entirely with fc-ui components.

### Project Task Manager
![Task Manager App](docs/assets/images/task-manager.png)

A powerful task management application used to track the development of this UI library. Features drag-and-drop task organization with smooth animations, showcasing the library's advanced capabilities.

## 🚀 Installation

> **Note:** Requires Rust 1.90 or newer on the stable toolchain. Install with: `rustup toolchain install stable`

This crate publishes as `fc-ui` from the `freefcw/fc-ui` repository. The crate
root is `fc_ui`, so `use fc_ui::*;` imports from it. The crates.io package
named `adabraka-ui` is the unrelated upstream Augani release line (still at
0.3.9) and does not track this fork.

Add fc-ui to your `Cargo.toml`:

```toml
[dependencies]
fc-ui = "0.10"
gpui = { package = "fc-gpui", version = "0.14.1" }
```

To track the development branch instead of a release, use
`fc-ui = { git = "https://github.com/freefcw/fc-ui" }`.

Optional heavier components are feature-gated. Enable them only when needed:

```toml
[dependencies]
fc-ui = { version = "0.10", features = ["editor", "editor-languages", "qrcode"] }
```

- `editor`: enables the editor component and pulls in `ropey` plus core `tree-sitter`
- `editor-languages`: adds the bundled tree-sitter grammars for syntax highlighting
- `qrcode`: enables `QRCodeComponent`
- `accessibility`: enables GPUI's native AccessKit adapters; enabled by default
- `image-format-png`, `image-format-jpeg`: image decoders for `Avatar`, `ImageViewer`,
  `VideoPlayer`, and `FileUpload`; both are enabled by default. Add the other
  `image-format-*` flags (or `image-default-formats`) if you need more formats —
  without a decoder for a given format, images of that format render blank.

### Linux audio dependency

The `audio` feature uses `cpal`, which on Linux links against ALSA. Install the
development headers before building:

```bash
sudo apt-get install libasound2-dev
```

### Font Feature Flags

Bundled fonts are gated behind feature flags for binary size control:

- `bundled-fonts` (default) — all 6 font files (~2.1 MB)
- `bundled-fonts-inter` — Inter Regular + Medium + SemiBold + Bold
- `bundled-fonts-inter-minimal` — Inter Regular + SemiBold only
- `bundled-fonts-mono` — JetBrains Mono Regular only
- `bundled-fonts-mono-full` — JetBrains Mono Regular + Bold
- Individual: `font-inter-regular`, `font-inter-medium`, `font-inter-semibold`, `font-inter-bold`, `font-mono-regular`, `font-mono-bold`

Downstream crates can disable default fonts and register their own via `cx.text_system().add_fonts(...)`.

### Accessibility Status

The accessibility feature is enabled by default. The following components currently have integration-tested AccessKit semantics:

| Component | Verified semantics |
| --- | --- |
| Button | Role, accessible label, disabled and loading states |
| Checkbox | Role, label, checked, mixed, disabled states |
| Select | Role, label, selected value or placeholder, expanded state, list/option hierarchy, disabled state, expand/collapse/select actions |
| Input | Text/password roles, label, description, value, placeholder, required, invalid, disabled states |
| Textarea | Multiline role, label, description, value, placeholder, required, invalid, disabled states |
| NumberStepper | Group name, visible value label, decrement and increment button names, disabled state |
| Dialog | Modal role, title, description, readable close-button label, content and footer preserved across redraws |

Other components may provide keyboard interaction but do not yet carry the same screen-reader support guarantee. Coverage is being expanded component by component.

For local co-development, point `gpui` at your checked-out fork instead:

```toml
gpui = { package = "fc-gpui", path = "../fc-gpui/crates/gpui-compat", default-features = false, features = ["font-kit", "wayland", "x11", "windows-manifest"] }
```

## What's New in v0.8.0

### v0.8.0 - Tested Accessibility & Renderer Gates
- Accessibility is enabled by default, with integration-tested AccessKit semantics for Button, Checkbox, Select, Input, and Dialog
- Select supports assistive expand, collapse, and option-selection actions through a complete settings-dialog flow
- Dialog slots now use render builders so header, body, and footer content survive redraws; migrate `.child(...)` and `.footer(...)` calls to closures
- macOS and Windows real-renderer smoke jobs verify nonblank form and Popover/Select scenes
- The GPUI dependency now targets the official `fc-gpui` v0.11.0 release

See [CHANGELOG.md](CHANGELOG.md#080---2026-07-28) for migration notes.

### v0.7.0 - App-Scoped State & Reliability
- Themes are now stored per GPUI `App`; call `use_theme(cx)` from render code
- Input-family callbacks use one state-owned subscription instead of accumulating detached subscriptions during render
- Editor parse results are revision-checked before commit, preventing stale syntax trees
- Initialization is complete and idempotent across root and component-specific entry points
- Numeric chart, animation, and virtual-list contracts now reject or sanitize invalid values

See [CHANGELOG.md](CHANGELOG.md#070---2026-07-22) for migration notes.

### v0.6.0 - Smaller Footprint & Modernized Deps
- New **font feature flags** (`bundled-fonts`, `bundled-fonts-inter`, `bundled-fonts-inter-minimal`, `bundled-fonts-mono`, `bundled-fonts-mono-full`, plus per-weight flags) — embed only the font weights you need, or skip the bundled ~2.1 MB entirely
- Editor and QR rendering moved behind opt-in `editor` / `editor-languages` / `qrcode` Cargo features
- PNG and JPEG decoding are enabled by default; the remaining `image-format-*` decoders stay opt-in
- HTTP backend switched from `isahc` to `zed-reqwest` (`reqwest::blocking` over `smol::unblock`)
- Replaced direct `once_cell` usage with `std::sync::{OnceLock, LazyLock}`
- Bumped `fc-gpui` and refreshed `Cargo.lock`

See [CHANGELOG.md](CHANGELOG.md#060---2026-05-10) for migration notes.

### v0.5.0 - GPUI 0.6 Alignment
- Updated the repository baseline to `fc-gpui v0.6.0`
- Kept the installation flow on `git` dependencies so the current branch matches the upstream fork before a crates.io release
- Refreshed README, changelog, and docs site snippets to match the current install path

### v0.3.3 - Editor UTF-8 Bug Fix
- Fixed rope byte/char offset mismatch that caused cursor drift and incorrect text placement in files with multi-byte UTF-8 characters

### v0.3.2 - Clean Build
- Suppressed all compiler warnings across charts and components for a zero-warning build

### v0.3.1 - Editor Improvements
- Fixed editor cursor positioning with horizontal scroll offset
- Fixed UTF-8 backspace/delete handling in the editor

### v0.3.0 - Major Release
Published full fc-gpui ecosystem to crates.io, GPUI fork enhancements (inset shadows, letter spacing, squircle corners, text shadows, animation cancellation), 5 new components (Form, InfiniteScroll, SortableList, DataGrid, Animation Builder), comprehensive animation/polish system with 30+ easings, spring physics, gestures, and exit animations.

---

## Quick Start

```rust
use fc_ui::prelude::*;
use gpui::*;

fn main() {
    Application::new().run(|cx| {
        // Initialize the UI library
        fc_ui::init(cx);

        // Install a theme
        install_theme(cx, Theme::dark());

        cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("My App".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| MyApp::new()),
        ).unwrap();
    });
}

struct MyApp;

impl MyApp {
    fn new() -> Self {
        Self
    }
}

impl Render for MyApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        VStack::new()
            .p(px(32.0))
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(24.0))
                    .font_weight(FontWeight::BOLD)
                    .child("Welcome to fc-ui!")
            )
            .child(
                Button::new("get-started", "Get Started")
                    .variant(ButtonVariant::Default)
                    .on_click(|_event, _window, _cx| {
                        println!("Button clicked!");
                    })
            )
    }
}
```

## HTTP Initialization

`fc_ui::init(cx)` initializes the UI library without changing GPUI's application-wide HTTP client. This is the safe default for applications that already configure networking, proxies, authentication, or certificates.

With the default `http` feature, opt into the built-in client when remote images need it. Its user agent is generated from the crate version, for example `fc-ui/0.8.1`:

```rust
fc_ui::try_init_with(
    cx,
    fc_ui::HttpSetup::Default,
).expect("fc-ui initialization should succeed");
```

A caller can supply its own user agent instead:

```rust
fc_ui::try_init_with(
    cx,
    fc_ui::HttpSetup::UserAgent(
        concat!("my-app/", env!("CARGO_PKG_VERSION")).into(),
    ),
).expect("HTTP client initialization should succeed");
```

An application that has already installed its own HTTP client can use the regular initializer:

```rust
cx.set_http_client(app_http_client);
fc_ui::init(cx);
```

For an explicit fallible path, pass `HttpSetup::PreserveExisting` to `try_init_with` instead. Root initialization entry points are alternatives: `init` is idempotent, while `try_init_with` returns `InitError::AlreadyInitialized` if an earlier root initialization would cause its HTTP policy to be ignored. The compatibility helpers `init_http` and `init_http_with_user_agent` explicitly replace the current client and report construction failures to standard error; their `try_*` counterparts return `HttpInitError`.

## 🎨 Component Customization with Styled Trait

**All 49 styled demos implement the `Styled` trait**, giving you complete control over styling!

### Full Customization Support

Every component can be customized using GPUI's powerful styling API. Apply any styling method to any component:

```rust
Button::new("custom-btn", "Click Me")
    .variant(ButtonVariant::Default)  // Use built-in variant
    .bg(rgb(0x8b5cf6))                 // Custom background
    .p_8()                              // Custom padding
    .rounded_xl()                       // Custom border radius
    .border_2()                         // Custom border
    .border_color(rgb(0xa78bfa))        // Custom border color
    .shadow_lg()                        // Shadow effect
    .w_full()                           // Full width
```

### Available Styling Methods

**Backgrounds & Colors:**
- `.bg(color)` - Background color
- `.text_color(color)` - Text color
- `.border_color(color)` - Border color

**Spacing:**
- `.p_4()`, `.p_8()` - Padding (all sides)
- `.px_6()`, `.py_4()` - Padding (horizontal/vertical)
- `.m_4()`, `.mx_auto()` - Margins

**Borders & Radius:**
- `.border_2()`, `.border_4()` - Border width
- `.rounded_sm()`, `.rounded_lg()`, `.rounded_xl()` - Border radius
- `.rounded(px(16.0))` - Custom radius

**Sizing:**
- `.w_full()`, `.h_full()` - Full width/height
- `.w(px(300.0))`, `.h(px(200.0))` - Custom dimensions
- `.min_w()`, `.max_w()` - Min/max constraints

**Effects:**
- `.shadow_sm()`, `.shadow_lg()` - Shadow effects
- `.opacity()` - Opacity control

**And hundreds more!** Any GPUI styling method works.

### Philosophy: Good Defaults, Complete Control

Following the [shadcn/ui philosophy](https://ui.shadcn.com/docs):

> Components ship with sensible defaults that you can completely override.

fc-ui provides **great defaults AND 100% control** over every component's styling!

### Examples

Every component now has a `*_styled_demo.rs` example showing full customization capabilities:

```bash
just run-example button_styled_demo
just run-example input_styled_demo
just run-example data_table_styled_demo
# ... and 46 more!
```

## Theme System

### Overview

fc-ui provides a complete theming system with semantic color tokens inspired by shadcn/ui. Themes include both light and dark variants with carefully chosen colors for accessibility and visual hierarchy.

### Basic Usage

```rust
use fc_ui::theme::{install_theme, Theme, use_theme};

// In your app initialization
install_theme(cx, Theme::dark()); // or Theme::light()

// In your render method
fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let theme = use_theme(cx);

    div()
        .bg(theme.tokens.background)
        .text_color(theme.tokens.foreground)
        .child("Themed content")
}
```

### Available Themes

All 18 presets are installed explicitly with `theme::install_theme(cx, theme)`; the library does not track the OS light/dark appearance automatically.

Host semantic colors sit on top of the preset. `install_token_overrides` survives a later `install_theme`, so switching light and dark keeps the brand primary, ring, and the other overridden colors. `use_theme` returns the merged theme. `clear_token_overrides` restores the preset.

- `Theme::light()` / `Theme::dark()` - Base light and dark themes with proper contrast
- `Theme::dracula()`, `Theme::nord()`, `Theme::monokai_pro()`, `Theme::tokyo_night()`, `Theme::catppuccin_mocha()`, `Theme::rose_pine()` - Editor-inspired palettes
- `Theme::midnight_blue()`, `Theme::forest_grove()`, `Theme::sunset_amber()`, `Theme::ocean_breeze()`, `Theme::coral_reef()`, `Theme::lavender_dreams()`, `Theme::mint_fresh()`, `Theme::peachy_keen()`, `Theme::sky_blue()`, `Theme::cherry_blossom()` - Accent palettes

### Theme Tokens

The theme system provides semantic color tokens:

```rust
// Background colors
background, card, popover, muted

// Text colors
foreground, card_foreground, popover_foreground, muted_foreground

// Interactive colors
primary, primary_foreground, secondary, secondary_foreground
accent, accent_foreground, destructive, destructive_foreground

// UI elements
border, input, ring

// Spacing and sizing
radius_sm, radius_md, radius_lg
font_family, font_mono
```

## Layout Utilities

### VStack and HStack

Vertical and horizontal stack layouts with consistent spacing.

```rust
// Vertical stack
VStack::new()
    .spacing(px(16.0))  // Gap between children
    .align(Align::Center)  // Cross-axis alignment
    .padding(px(24.0))
    .child(Text::new("Item 1"))
    .child(Text::new("Item 2"))

// Horizontal stack
HStack::new()
    .spacing(px(12.0))
    .justify(Justify::Between)  // Main-axis justification
    .align(Align::Center)
    .child(Button::new("cancel", "Cancel"))
    .child(Button::new("save", "Save").variant(ButtonVariant::Default))
```

### Grid Layout

```rust
Grid::new()
    .cols(3)  // 3 columns
    .gap(px(16.0))
    .child(card1)
    .child(card2)
    .child(card3)
```

### Layout Options

- **Align**: `Start`, `Center`, `End`, `Stretch`
- **Justify**: `Start`, `Center`, `End`, `Between`, `Around`, `Evenly`
- **Flow**: `Horizontal`, `Vertical` (for wrapping)

## Components

### Text Component

The Text component provides consistent typography with built-in theming and font handling.

```rust
use fc_ui::components::text::*;

// Semantic heading variants
h1("Page Title")
h2("Section Title")
h3("Subsection")
h4("Minor Heading")

// Body text variants
body("Regular paragraph text")
body_large("Larger body text for lead paragraphs")
body_small("Smaller body text")
caption("Small text for captions and metadata")

// Label variants
label("Form Label")
label_small("Compact Label")

// Code/monospace text
code("fn main() { }")
code_small("let x = 42;")

// Muted text (secondary color)
muted("Secondary information")
muted_small("Small secondary text")

// Custom styling
Text::new("Custom text")
    .size(px(18.0))
    .weight(FontWeight::BOLD)
    .color(rgb(0x3b82f6).into())
    .underline()
    .no_wrap()  // Single line
    .truncate()  // Add ellipsis when too long

// Builder pattern with variants
Text::new("Styled text")
    .variant(TextVariant::H2)
    .color(theme.tokens.primary)
```

**Benefits:**
- ✓ No need to manually apply `font_family()` on every text element
- ✓ Consistent typography across your application
- ✓ Easy to change fonts globally by updating the theme
- ✓ Semantic variants for proper content hierarchy
- ✓ Builder pattern for flexible customization

### Buttons

```rust
// Basic button
Button::new("click-me", "Click me")
    .on_click(|_event, _window, _cx| {
        println!("Clicked!");
    })

// Styled variants
Button::new("primary", "Primary").variant(ButtonVariant::Default)
Button::new("secondary", "Secondary").variant(ButtonVariant::Secondary)
Button::new("outline", "Outline").variant(ButtonVariant::Outline)
Button::new("ghost", "Ghost").variant(ButtonVariant::Ghost)
Button::new("link", "Link").variant(ButtonVariant::Link)
Button::new("destructive", "Destructive").variant(ButtonVariant::Destructive)

// Sizes
Button::new("small", "Small").size(ButtonSize::Sm)
Button::new("medium", "Medium").size(ButtonSize::Md)  // default
Button::new("large", "Large").size(ButtonSize::Lg)

// States
Button::new("disabled", "Disabled").disabled(true)

// Icon buttons
IconButton::new(IconSource::Named("search".to_string()))
    .size(px(32.0))
    .on_click(handler)
```

### Input Components

#### Text Input

```rust
// Basic text input
let input_state = cx.new(|cx| InputState::new(cx));

Input::new(&input_state)
    .placeholder("Enter text...")
    .variant(InputVariant::Default)
    .size(InputSize::Md)

// Variants
Input::new(&input_state)
    .variant(InputVariant::Outline)
    .variant(InputVariant::Ghost)

// Password input with eye icon toggle
Input::new(&input_state)
    .password(true)  // Enables eye icon toggle for show/hide
    .placeholder("Enter password")

// With prefix/suffix
Input::new(&input_state)
    .prefix(div().child("🔍"))
    .suffix(Button::new("clear", "Clear").size(ButtonSize::Sm))
```

#### Checkbox

```rust
Checkbox::new("checkbox-id")
    .label("Check me")
    .checked(false)
    .on_click(cx.listener(|view, checked, _window, cx| {
        view.is_checked = *checked;
        cx.notify();
    }))

// Sizes
Checkbox::new("small").size(CheckboxSize::Sm)
Checkbox::new("medium").size(CheckboxSize::Md)
Checkbox::new("large").size(CheckboxSize::Lg)

// States
Checkbox::new("disabled").disabled(true)
Checkbox::new("indeterminate").indeterminate(true)
```

#### Toggle

```rust
Toggle::new("toggle-id")
    .label("Enable feature")
    .checked(true)
    .on_click(cx.listener(|view, checked, _window, cx| {
        view.feature_enabled = *checked;
        cx.notify();
    }))

// Sizes and variants available
```

#### Slider

Interactive slider for selecting numeric values with horizontal and vertical orientations:

```rust
// Create slider state
let slider_state = cx.new(|cx| {
    let mut state = SliderState::new(cx);
    state.set_min(0.0, cx);
    state.set_max(100.0, cx);
    state.set_value(50.0, cx);
    state.set_step(1.0, cx);
    state
});

// Horizontal slider (default)
Slider::new(slider_state.clone())
    .size(SliderSize::Md)
    .show_value(true)
    .on_change(|value, _window, _cx| {
        println!("Value changed: {}", value);
    })

// Vertical slider
Slider::new(slider_state.clone())
    .vertical()
    .size(SliderSize::Lg)
    .show_value(true)

// Sizes
Slider::new(slider_state.clone()).size(SliderSize::Sm)  // Small
Slider::new(slider_state.clone()).size(SliderSize::Md)  // Medium (default)
Slider::new(slider_state.clone()).size(SliderSize::Lg)  // Large

// Disabled state
Slider::new(slider_state.clone()).disabled(true)

// Full Styled trait support for custom styling
Slider::new(slider_state.clone())
    .w(px(400.0))
    .bg(rgb(0x1e293b))
    .p(px(16.0))
    .rounded(px(12.0))
    .border_2()
    .border_color(rgb(0x3b82f6))
```

#### Select Dropdown

```rust
let options = vec![
    SelectOption::new("option1", "Option 1"),
    SelectOption::new("option2", "Option 2"),
];

Select::new(cx)
    .options(options)
    .selected_index(Some(0))
    .placeholder("Choose an option")
    .on_change(cx.listener(|view, selected_value, _window, cx| {
        view.selected_option = Some(selected_value.clone());
        cx.notify();
    }))

// Features
Select::new(cx)
    .searchable(true)      // Enable search
    .clearable(true)       // Show clear button
    .loading(true)         // Show loading state
    .disabled(true)        // Disable interaction
```

#### Textarea

```rust
let textarea_state = cx.new(|cx| TextareaState::new(cx));

Textarea::new(&textarea_state)
    .placeholder("Enter your message...")
    .rows(4)
    .auto_grow(true)
    .max_rows(12)
```

#### SearchInput

Advanced search input with filters, case sensitivity, and results count:

```rust
use fc_ui::components::search_input::*;

// Create search input with filters
let search = cx.new(|cx| SearchInput::new(cx)
    .filters(vec![
        SearchFilter::new("*.rs", "rs"),
        SearchFilter::new("*.toml", "toml"),
        SearchFilter::new("*.md", "md"),
    ], cx)
    .on_search(move |query, app_cx| {
        // Handle search query
        println!("Searching for: {}", query);
    }, cx)
    .on_filter_toggle(move |index, app_cx| {
        // Handle filter toggle
        println!("Toggled filter: {}", index);
    }, cx)
);

// Update results count from your component
search.update(cx, |search, cx| {
    search.state().update(cx, |state, cx| {
        state.set_results_count(Some(42), cx);
    });
});

// Check filter states
let active_filters = search.read(cx).state().read(cx).active_filters();
let case_sensitive = search.read(cx).state().read(cx).case_sensitive();
```

**Features:**
- ✓ Search icon and clear button
- ✓ Filter badges/chips that can be toggled
- ✓ Case-sensitive toggle (Aa button)
- ✓ Regex mode toggle (.* button)
- ✓ Loading state indicator
- ✓ Results count display
- ✓ Real-time search callbacks
- ✓ Platform-aware styling

#### ColorPicker

Full-featured color picker with multiple color modes and recent color history:

```rust
use fc_ui::components::color_picker::*;

// Create color picker state
let color_state = cx.new(|_| ColorPickerState::new(hsla(210.0, 0.7, 0.5, 1.0)));

// Render color picker
ColorPicker::new("picker-id", color_state.clone())
    .show_alpha(true)
    .on_change({
        let state = color_state.clone();
        move |color, _window, cx| {
            state.update(cx, |s, cx| {
                s.set_color(color);
                cx.notify();
            });
            println!("Color changed: {:?}", color);
        }
    })

// With custom swatches
ColorPicker::new("custom-picker", color_state.clone())
    .swatches(vec![
        hsla(0.0, 0.8, 0.5, 1.0),   // Red
        hsla(120.0, 0.7, 0.5, 1.0), // Green
        hsla(240.0, 0.8, 0.6, 1.0), // Blue
    ])
    .show_alpha(false)
```

**Features:**
- ✓ Three color modes: HSL, RGB, HEX with easy switching
- ✓ Color preview with live updates
- ✓ Recent colors history (stores last 10)
- ✓ Custom color swatches
- ✓ Optional alpha/opacity slider
- ✓ Copy to clipboard (HEX format)
- ✓ Popover-based UI for clean integration
- ✓ Immediate UI updates without mouse movement

#### DatePicker

Advanced date picker with single date and date range selection:

```rust
use fc_ui::components::date_picker::*;
use fc_ui::components::calendar::*;

// Single date picker
let single_state = cx.new(|cx| DatePickerState::new(cx));

DatePicker::new(single_state.clone())
    .placeholder("Select a date")
    .on_select(cx.listener(|this, date, _window, cx| {
        println!("Selected: {:?}", date);
        cx.notify();
    }))

// Date range picker
let range_state = cx.new(|cx|
    DatePickerState::new_with_mode(DateSelectionMode::Range, cx)
);

DatePicker::new(range_state.clone())
    .placeholder("Select date range")
    .on_select(cx.listener(|this, _date, _window, cx| {
        let state = this.range_state.read(cx);
        if let Some(range) = state.selected_range {
            println!("Range: {} to {}", range.start, range.end);
        }
        cx.notify();
    }))

// With disabled dates
DatePicker::new(picker_state.clone())
    .disable_weekends()
    .disable_dates(vec![
        DateValue::new(2024, 12, 25), // Christmas
        DateValue::new(2024, 1, 1),   // New Year
    ])
```

**Features:**
- ✓ Single date and date range selection modes
- ✓ Visual range highlighting with colored backgrounds
- ✓ Disabled dates with greyed-out styling
- ✓ Weekend disabling helper
- ✓ Auto-close popover after selection
- ✓ Multiple date formats (ISO, US, EU, custom)
- ✓ Locale support for internationalization
- ✓ Month navigation with year selection
- ✓ Today button for quick selection
- ✓ Immediate UI updates

#### Combobox

Searchable dropdown with single and multi-select support:

```rust
use fc_ui::components::combobox::*;

// Create combobox state
let combobox_state = cx.new(|_| ComboboxState::new());

// Single select
Combobox::new(combobox_state.clone())
    .items(vec!["Apple", "Banana", "Cherry", "Date"])
    .placeholder("Select a fruit...")
    .on_select(cx.listener(|this, item, _window, cx| {
        println!("Selected: {}", item);
        cx.notify();
    }))

// Multi-select
Combobox::new(multi_state.clone())
    .items(vec!["Rust", "Python", "JavaScript", "Go"])
    .placeholder("Select languages...")
    .multi_select(true)
    .on_select(cx.listener(|this, items, _window, cx| {
        println!("Selected items: {:?}", items);
        cx.notify();
    }))

// With custom display
Combobox::new(custom_state.clone())
    .items(users)
    .display_fn(|user| format!("{} <{}>", user.name, user.email))
    .search_fn(|user, query| {
        user.name.contains(query) || user.email.contains(query)
    })
```

**Features:**
- ✓ Single and multi-select modes
- ✓ Real-time search/filter with immediate updates
- ✓ Keyboard navigation (arrow keys, Enter, Escape)
- ✓ Custom display and search functions
- ✓ Clear selection button
- ✓ Badge display for multi-select
- ✓ Popover-based dropdown
- ✓ Empty state handling
- ✓ Disabled state support

#### Editor

A high-performance multi-line code editor with syntax highlighting, perfect for SQL queries and code editing:

> Requires the `editor` feature. For syntax highlighting grammars, also enable `editor-languages`.

```rust
// Create editor state
let editor_state = cx.new(|cx| {
    let mut state = EditorState::new(cx);
    state.set_language(Language::Sql, cx);
    state.set_content("SELECT * FROM users;", cx);
    state
});

// Render editor
Editor::new(&editor_state)
    .language(Language::Sql, cx)
    .min_lines(10)
    .show_line_numbers(true, cx)

// Get content
let content = editor.get_content(cx);
```

**Features:**
- ✓ Real-time syntax highlighting using syntect
- ✓ Full keyboard navigation (arrows, Home, End, Page Up/Down)
- ✓ Mouse selection support with drag and click
- ✓ Copy/paste/cut clipboard operations
- ✓ Line numbers with proper gutter
- ✓ Vertical scrolling for large files
- ✓ Language support (SQL, PlainText - extensible)
- ✓ EntityInputHandler for OS-level text input

**Keyboard Shortcuts:**
- `Ctrl+A` / `Cmd+A` - Select all
- `Ctrl+C` / `Cmd+C` - Copy
- `Ctrl+X` / `Cmd+X` - Cut
- `Ctrl+V` / `Cmd+V` - Paste
- Arrow keys - Navigate cursor
- `Shift + Arrow` - Extend selection
- `Home` / `End` - Jump to line start/end
- `Ctrl+Home` / `Cmd+Up` - Jump to document start
- `Ctrl+End` / `Cmd+Down` - Jump to document end
- `Page Up` / `Page Down` - Scroll by page

**Example:**
```rust
struct MyApp {
    editor_state: Entity<EditorState>,
}

impl MyApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let editor_state = cx.new(|cx| {
            let mut state = EditorState::new(cx);
            state.set_language(Language::Sql, cx);
            state.set_content(
                "-- Sample SQL Query\n\
                SELECT id, name, email \n\
                FROM users \n\
                WHERE created_at >= '2024-01-01';",
                cx,
            );
            state
        });

        Self { editor_state }
    }
}

impl Render for MyApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(
                Editor::new(&self.editor_state)
                    .language(Language::Sql, cx)
                    .min_lines(20)
                    .show_line_numbers(true, cx)
            )
    }
}
```

### Progress & Loading Indicators

Display progress for long-running operations with progress bars and spinners.

#### ProgressBar

Linear progress indicators with determinate and indeterminate modes:

```rust
use fc_ui::components::progress::*;

// Determinate progress (0.0 to 1.0)
ProgressBar::new(0.75)  // 75% complete

// With label and percentage
ProgressBar::new(0.45)
    .label("Uploading files...")
    .show_percentage(true)

// Different variants
ProgressBar::new(0.8)
    .variant(ProgressVariant::Success)
    .label("Upload complete")

ProgressBar::new(0.6)
    .variant(ProgressVariant::Warning)
    .label("Storage almost full")

ProgressBar::new(0.4)
    .variant(ProgressVariant::Destructive)
    .label("Critical: Low memory")

// Different sizes
ProgressBar::new(0.5).size(ProgressSize::Sm)  // Thin (4px)
ProgressBar::new(0.5).size(ProgressSize::Md)  // Default (8px)
ProgressBar::new(0.5).size(ProgressSize::Lg)  // Large (12px)

// Indeterminate (loading animation)
ProgressBar::indeterminate()
    .label("Loading...")

ProgressBar::indeterminate()
    .variant(ProgressVariant::Success)
    .label("Syncing data...")
```

#### CircularProgress / Spinner

Circular progress indicators and loading spinners:

```rust
// Determinate circular progress
CircularProgress::new(0.75)  // 75% complete

// Indeterminate spinner
CircularProgress::indeterminate()

// With variants
CircularProgress::indeterminate()
    .variant(ProgressVariant::Success)
    .size(px(32.0))

CircularProgress::indeterminate()
    .variant(ProgressVariant::Warning)
    .size(px(48.0))

CircularProgress::indeterminate()
    .variant(ProgressVariant::Destructive)
    .size(px(64.0))
```

**Features:**
- ✓ Determinate and indeterminate modes
- ✓ Multiple variants (Default, Success, Warning, Destructive)
- ✓ Configurable sizes
- ✓ Optional labels and percentage display
- ✓ Smooth animations for indeterminate state
- ✓ Consistent with shadcn/ui design language

**Use Cases:**
- File uploads/downloads
- Data synchronization
- Processing operations
- Loading states
- Installation progress

### Data Display

#### Table

```rust
let columns = vec![
    Column::new("name", "Name").sortable(true),
    Column::new("email", "Email").sortable(true),
    Column::new("role", "Role"),
];

Table::new(cx)
    .columns(columns)
    .data(user_data)
    .sortable(true)
    .on_row_click(|user, _window, _cx| {
        println!("Clicked user: {}", user.name);
    })
```

#### DataTable

High-performance table for large datasets:

```rust
let columns = vec![
    ColumnDef::new("id", "ID", |u: &User| u.id.clone().into()).width(px(80.0)),
    ColumnDef::new("name", "Name", |u: &User| u.name.clone().into()).width(px(200.0)),
    ColumnDef::new("email", "Email", |u: &User| u.email.clone().into()).width(px(250.0)),
];

DataTable::new(data, columns, cx)
    .on_row_click(|_idx, item, _window, _cx| {
        println!("Selected: {:?}", item);
    })
```

When replacing data from a window event, use the window-aware reset methods so
index-based row selections are cleared and `on_selection_change` is notified:

```rust
table.set_data_with_window(new_data, window, cx);
table.virtual_reset_with_window(total_items, page_size, window, cx);
```

#### Badge

```rust
Badge::new("New")
Badge::new("12").variant(BadgeVariant::Secondary)
Badge::new("Error").variant(BadgeVariant::Destructive)
```

#### Card

```rust
Card::new()
    .header(div().child("Card Title"))
    .content(div().child("Card content goes here"))
    .footer(div().child("Card footer"))
```

### Navigation

#### Sidebar

```rust
let items = vec![
    SidebarItem::new("dashboard", "Dashboard")
        .with_icon(IconSource::Named("home".to_string())),
    SidebarItem::new("settings", "Settings")
        .with_icon(IconSource::Named("settings".to_string()))
        .with_badge("3".to_string()),
];

Sidebar::new(cx)
    .items(items)
    .selected_id("dashboard".to_string())
    .variant(SidebarVariant::Collapsible)
    .position(SidebarPosition::Left)
    .expanded_width(px(280.0))
    .collapsed_width(px(64.0))
    .on_select(cx.listener(|view, id, _window, cx| {
        view.current_page = id.clone();
        cx.notify();
    }))
```

#### Tabs

```rust
let tabs = vec![
    TabItem::new("tab1", "Overview"),
    TabItem::new("tab2", "Settings").with_icon(IconSource::Named("settings".to_string())),
];

let panels = vec![
    TabPanel::new("tab1", div().child("Overview content")),
    TabPanel::new("tab2", div().child("Settings content")),
];

Tabs::new()
    .tabs(tabs)
    .panels(panels)
    .selected_index(0)
    .on_change(cx.listener(|view, index, _window, cx| {
        view.active_tab = *index;
        cx.notify();
    }))
```

#### Breadcrumbs

```rust
let items = vec![
    BreadcrumbItem::new("home", "Home"),
    BreadcrumbItem::new("projects", "Projects"),
    BreadcrumbItem::new("current", "Current Project"),
];

Breadcrumbs::new(cx)
    .items(items)
    .on_click(cx.listener(|view, id, _window, cx| {
        view.navigate_to(id.clone());
        cx.notify();
    }))
```

#### Tree

```rust
let nodes = vec![
    TreeNode::new("root", "Root")
        .with_children(vec![
            TreeNode::new("child1", "Child 1"),
            TreeNode::new("child2", "Child 2")
                .with_children(vec![
                    TreeNode::new("grandchild", "Grandchild"),
                ]),
        ]),
];

Tree::new(cx)
    .nodes(nodes)
    .selected_id(Some("child1".to_string()))
    .expanded_ids(vec!["root".to_string()])
    .on_select(cx.listener(|view, id, _window, cx| {
        view.selected_item = Some(id.clone());
        cx.notify();
    }))
```

#### Menu System

A comprehensive menu system for desktop applications with MenuBar, Menu, MenuItem, and ContextMenu components:

```rust
// MenuBar - Top-level horizontal menu bar
let file_menu = vec![
    MenuItem::new("new", "New File")
        .with_icon(IconSource::Named("file-plus".into()))
        .with_shortcut("Cmd+N")
        .on_click(|_window, _cx| println!("New file")),
    MenuItem::separator(),
    MenuItem::new("save", "Save")
        .with_shortcut("Cmd+S")
        .on_click(|_window, _cx| println!("Save")),
];

MenuBar::new(vec![
    MenuBarItem::new("file", "File").with_items(file_menu),
    MenuBarItem::new("edit", "Edit").with_items(edit_menu),
    MenuBarItem::new("view", "View").with_items(view_menu),
])

// MenuItem types
MenuItem::new("action", "Regular Action")  // Action item
MenuItem::checkbox("check", "Enable Feature", true)  // Checkbox
MenuItem::new("parent", "Submenu").with_children(vec![...])  // Submenu
MenuItem::separator()  // Visual divider

// Standalone Menu
Menu::new(vec![
    MenuItem::new("copy", "Copy")
        .with_icon(IconSource::Named("copy".into()))
        .with_shortcut("Cmd+C"),
    MenuItem::new("paste", "Paste")
        .with_icon(IconSource::Named("clipboard".into())),
])

// ContextMenu - Right-click context menu
ContextMenu::new(menu_items, position)
    .on_close(|_window, _cx| {
        // Handle close
    })
```

**Features:**
- ✓ MenuBar for application-level menus
- ✓ Nested submenus
- ✓ Checkbox and radio items
- ✓ Keyboard shortcuts display
- ✓ Icons and separators
- ✓ Disabled states
- ✓ Context menus for right-click interactions

#### Toolbar

Action bars with icon buttons, groups, and toggle states for desktop applications:

```rust
// Create toolbar with groups
let formatting_group = ToolbarGroup::new()
    .button(
        ToolbarButton::new("bold", IconSource::Named("bold".into()))
            .tooltip("Bold")
            .variant(ToolbarButtonVariant::Toggle)
            .pressed(is_bold)
            .on_click(|_window, _cx| toggle_bold())
    )
    .button(
        ToolbarButton::new("italic", IconSource::Named("italic".into()))
            .tooltip("Italic")
            .variant(ToolbarButtonVariant::Toggle)
            .pressed(is_italic)
    )
    .separator()
    .button(
        ToolbarButton::new("underline", IconSource::Named("underline".into()))
            .tooltip("Underline")
    );

Toolbar::new()
    .size(ToolbarSize::Md)
    .group(formatting_group)
    .group(alignment_group)

// Button variants
ToolbarButtonVariant::Default      // Regular button
ToolbarButtonVariant::Toggle      // Toggle button (pressed/unpressed)
ToolbarButtonVariant::Dropdown    // Shows dropdown indicator

// Sizes
ToolbarSize::Sm  // 32px buttons
ToolbarSize::Md  // 36px buttons (default)
ToolbarSize::Lg  // 40px buttons

// Toolbar items
ToolbarItem::Button(button)   // Button
ToolbarItem::Separator        // Visual separator
ToolbarItem::Spacer          // Flexible space (push to right)
```

**Features:**
- ✓ Icon buttons with tooltips
- ✓ Toggle states for formatting tools
- ✓ Button groups with separators
- ✓ Flexible spacers for layout control
- ✓ Multiple sizes
- ✓ Disabled states
- ✓ Dropdown button indicators

### Desktop-Specific Components

#### StatusBar

Bottom application status bar with three sections (left, center, right) for displaying app state and contextual information:

```rust
use fc_ui::navigation::status_bar::*;

// Create status bar with sections (capturing entity for callbacks)
let entity = cx.entity().clone();
cx.new(|_| {
    StatusBar::new()
        .left(vec![
            StatusItem::icon_text(IconSource::Named("file".into()), "main.rs"),
            StatusItem::text("Ln 42, Col 15"),
        ])
        .center(vec![
            StatusItem::text("Ready"),
        ])
        .right(vec![
            StatusItem::icon_badge(
                IconSource::Named("bell".into()),
                "3"
            )
            .badge_variant(BadgeVariant::Default)
            .tooltip("Notifications")
            .on_click({
                let entity = entity.clone();
                move |_window, app_cx| {
                    app_cx.update_entity(&entity, |this: &mut MyApp, cx| {
                        this.show_notifications(cx);
                    });
                }
            }),
            StatusItem::text("UTF-8")
                .tooltip("File Encoding")
                .on_click({
                    let entity = entity.clone();
                    move |_window, app_cx| {
                        app_cx.update_entity(&entity, |this: &mut MyApp, cx| {
                            this.change_encoding(cx);
                        });
                    }
                }),
            StatusItem::icon_text(IconSource::Named("git-branch".into()), "main")
                .tooltip("Git Branch"),
        ])
})

// Status item types
StatusItem::text("Text")                    // Text only
StatusItem::icon(IconSource::Named(...))    // Icon only
StatusItem::icon_text(icon, "Text")         // Icon with text
StatusItem::badge("3", "Tooltip")           // Badge only
StatusItem::icon_badge(icon, "3")           // Icon with badge

// Item customization
StatusItem::text("Clickable")
    .on_click({
        let entity = entity.clone();
        move |_window, app_cx| {
            app_cx.update_entity(&entity, |this: &mut MyApp, cx| {
                // Handle click
                cx.notify();
            });
        }
    })
    .tooltip("Tooltip text")
    .disabled(true)
    .badge_variant(BadgeVariant::Warning)
```

**Features:**
- ✓ Three sections: left, center, right
- ✓ Icons, text, and badges
- ✓ Click handlers for interactive items
- ✓ Tooltips
- ✓ Disabled states
- ✓ Badge variants (Default, Warning, Destructive)
- ✓ Consistent 28px height

#### KeyboardShortcuts

Display and organize keyboard shortcuts by category with platform-specific key formatting:

```rust
use fc_ui::components::keyboard_shortcuts::*;

cx.new(|_| {
    KeyboardShortcuts::new()
        .category("File", vec![
            ShortcutItem::new("New File", "cmd-n"),
            ShortcutItem::new("Open File", "cmd-o"),
            ShortcutItem::new("Save", "cmd-s"),
        ])
        .category("Edit", vec![
            ShortcutItem::new("Undo", "cmd-z"),
            ShortcutItem::new("Redo", "cmd-shift-z"),
            ShortcutItem::new("Cut", "cmd-x"),
        ])
        .category("View", vec![
            ShortcutItem::new("Toggle Sidebar", "cmd-b"),
            ShortcutItem::new("Zoom In", "cmd-="),
        ])
})

// Custom category
let category = ShortcutCategory::new("Custom", vec![
    ShortcutItem::new("Action", "ctrl-alt-k"),
]);

KeyboardShortcuts::new()
    .add_category(category)
```

**Features:**
- ✓ Organized by category
- ✓ Platform-specific key display (⌘ on macOS, Ctrl on Windows/Linux)
- ✓ Automatic key formatting (cmd-n → ⌘N)
- ✓ Clean, readable layout
- ✓ Monospace font for key bindings
- ✓ Hover effects
- ✓ Optional icons per shortcut

### Overlays

#### Command Palette

A searchable command palette (Cmd+K / Ctrl+K style) for quick access to application commands:

```rust
// Create commands
let commands = vec![
    Command::new("file.new", "New File")
        .icon(IconSource::Named("file-plus".into()))
        .description("Create a new file")
        .category("File")
        .shortcut("Cmd+N")
        .on_select(|_window, _cx| create_new_file()),

    Command::new("edit.find", "Find")
        .icon(IconSource::Named("search".into()))
        .description("Find text in current file")
        .category("Edit")
        .shortcut("Cmd+F"),
];

// Show command palette
if self.show_palette {
    CommandPalette::new(window, cx, commands)
        .on_close(|_window, _cx| {
            // Handle close
        })
}
```

**Features:**
- ✓ Fuzzy search with relevance scoring
- ✓ Command categories
- ✓ Icons and keyboard shortcuts display
- ✓ Full keyboard navigation (↑↓ arrows, Enter, Escape)
- ✓ Recent commands tracking
- ✓ Modal overlay with backdrop

### Overlays (continued)

#### Dialog

```rust
// Show dialog conditionally
div()
    .when(self.show_dialog, |this| {
        this.child(
            Dialog::new(cx)
                .title("Confirm Action")
                .content(div().child("Are you sure you want to proceed?"))
                .size(DialogSize::Md)
                .confirm_button(
                    Button::new("confirm", "Confirm")
                        .variant(ButtonVariant::Default)
                        .on_click(cx.listener(|view, _event, _window, cx| {
                            view.confirm_action(cx);
                        }))
                )
                .cancel_button(
                    Button::new("cancel", "Cancel")
                        .on_click(cx.listener(|view, _event, _window, cx| {
                            view.show_dialog = false;
                            cx.notify();
                        }))
                )
        )
    })
```

#### Popover

```rust
let popover_content = cx.new(|_cx| {
    PopoverContent::new().child(
        VStack::new()
            .p(px(16.0))
            .gap(px(8.0))
            .child(div().child("Popover content"))
            .child(Button::new("action", "Action"))
    )
});

Popover::new("popover-id")
    .trigger(Button::new("open-popover", "Open Popover"))
    .content(move |_, _| popover_content.clone())
    .anchor(Corner::TopLeft)
```

#### Toast Notifications

```rust
// In your app struct
toast_manager: Entity<ToastManager>,

// Initialize
fn new(cx: &mut App) -> Self {
    let toast_manager = cx.new(|cx| ToastManager::new(cx));
    Self { toast_manager }
}

// Show toast
fn show_success(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let toast = ToastItem::new(1, "Success!")
        .description("Operation completed successfully")
        .variant(ToastVariant::Success);

    self.toast_manager.update(cx, |manager, cx| {
        let id = manager.add_toast(toast, window, cx);
        // `id` can later be passed to `dismiss_toast`.
        let _ = id;
    });
}

// Render toast manager
fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    div()
        .child(self.toast_manager.clone())
        // ... other content
}
```

Migrating from the deprecated `gpui::toast` (fc-gpui 0.11 deprecates it in favor of
this crate): `ToastStack` → `ToastManager`, `Toast::body` → `ToastItem::description`,
`with_position` → `position`. `ToastItem::new` takes a placeholder id that the manager
reassigns. Variants, icons, manual dismiss, stacking caps, and theming have no upstream
equivalent — they are covered here.

### Animation System

fc-ui includes a professional animation system with smooth easing functions and spring physics:

```rust
use fc_ui::animations::*;

// Fade animations with cubic easing
div().with_animation("fade", presets::fade_in_normal(), |div, delta| {
    div.opacity(delta)
})

// Scale animations with back easing (subtle overshoot)
div().with_animation("scale", presets::scale_up(), |div, delta| {
    let scale = 0.5 + (0.5 * delta);
    div.size(px(100.0 * scale))
})

// Smooth scale without overshoot
div().with_animation("scale", presets::scale_up_smooth(), |div, delta| {
    let scale = 0.8 + (0.2 * delta);
    div.size(px(100.0 * scale))
})

// Slide animations with smooth cubic easing
div().with_animation("slide", presets::slide_in_left(), |div, delta| {
    div.ml(px(-200.0 * (1.0 - delta)))
})

// Spring-based slide (natural feeling)
div().with_animation("spring", presets::spring_slide_left(), |div, delta| {
    div.ml(px(-200.0 * (1.0 - delta)))
})

// Continuous animations
// Smooth pulse with helper function
div().with_animation("pulse", presets::pulse(), |div, delta| {
    let scale = pulse_scale(delta, 1.0, 1.15);
    div.size(px(80.0 * scale))
})

// Opacity pulse
div().with_animation("pulse-opacity", presets::pulse_slow(), |div, delta| {
    let opacity = pulse_opacity(delta, 0.4, 1.0);
    div.opacity(opacity)
})

// Shake with natural decay
div().with_animation("shake", presets::shake(), |div, delta| {
    let offset = shake_offset(delta, 12.0);
    div.ml(px(offset))
})
```

**Animation Features:**
- ✓ Professional cubic-bezier easing functions (quad, cubic, quart, expo)
- ✓ Spring physics for natural motion
- ✓ Back easing with subtle overshoot for emphasis
- ✓ Helper functions for pulse, shake, and bounce patterns
- ✓ Multiple timing presets (ultra-fast to extra-slow)
- ✓ Smooth, polished animations that feel professional

**Available Easing Functions:**
- `ease_out_cubic` - Most natural for UI (default)
- `ease_in_out_cubic` - Smooth acceleration and deceleration
- `ease_out_quad` - Gentle deceleration
- `ease_out_quart` - Very smooth deceleration
- `ease_out_expo` - Dramatic deceleration
- `ease_out_back` - Slight overshoot for emphasis
- `spring` - Natural bouncy effect
- `smooth_spring` - Subtle spring (recommended for UI)

**Animation Presets:**
- Fade: `fade_in_quick()`, `fade_in_normal()`, `fade_in_slow()`
- Scale: `scale_up()`, `scale_up_smooth()`, `scale_down()`
- Slide: `slide_in_left/right/top/bottom()`, `spring_slide_left/right()`
- Pulse: `pulse()`, `pulse_fast()`, `pulse_slow()`
- Interactive: `shake()`, `shake_strong()`, `bounce_in()`, `spring()`

### Scrolling

Scrollable containers automatically include padding to ensure content at the bottom is fully visible.

```rust
use fc_ui::components::{scrollable::*, scrollbar::*};

// Default scrolling with 24px padding (recommended)
div()
    .size_full()
    .child(
        scrollable_vertical(
            VStack::new()
                .gap(px(16.0))
                // ... many items
                .child(item1)
                .child(item2)
                // ...
        )
    )

// Custom padding amount
scrollable_vertical_with_padding(content, px(32.0))

// No padding (use carefully - items may be cut off at the bottom)
Scrollable::new(ScrollbarAxis::Vertical, content)
    .no_padding()

// Both directions
scrollable_both(content)
scrollable_both_with_padding(content, px(16.0))
```

**Features:**
- ✓ Default 24px padding prevents content from being cut off at the bottom
- ✓ Customizable padding for different use cases
- ✓ Can disable padding when needed
- ✓ Smooth, macOS-style scrollbars that auto-hide
- ✓ Support for vertical, horizontal, or both directions

## Icon System

fc-ui provides flexible icon support with both named icons and custom icon paths. **Note:** Icon assets are **not bundled** with the library to keep the bundle size small. You need to provide your own icon assets.

### Setting Up Icon Assets

To use icons in your application, you need to:

1. **Download icon assets** (we recommend [Lucide Icons](https://lucide.dev/) or [Heroicons](https://heroicons.com/))
2. **Configure the icon base path** in your application initialization
3. **Set up GPUI's AssetSource** to load the icons

```rust
use fc_ui::prelude::*;
use gpui::*;
use std::path::PathBuf;

// Define your asset source
struct Assets {
    base: PathBuf,
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        std::fs::read(self.base.join(path))
            .map(|data| Some(std::borrow::Cow::Owned(data)))
            .map_err(|err| err.into())
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        std::fs::read_dir(self.base.join(path))
            .map(|entries| {
                entries
                    .filter_map(|entry| {
                        entry.ok().and_then(|e| {
                            e.file_name().to_str().map(|s| SharedString::from(s.to_string()))
                        })
                    })
                    .collect()
            })
            .map_err(|err| err.into())
    }
}

fn main() {
    Application::new()
        .with_assets(Assets {
            base: PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        })
        .run(|cx| {
            // Initialize the UI library
            fc_ui::init(cx);

            // Configure where icons are located
            // This path is relative to your CARGO_MANIFEST_DIR
            fc_ui::set_icon_base_path("assets/icons");

            // Install theme
            install_theme(cx, Theme::dark());

            // ... rest of your app
        });
}
```

### Using Icons

Once configured, you can use icons in two ways:

#### Named Icons

Named icons are automatically resolved using the configured base path:

```rust
use fc_ui::components::icon_source::IconSource;

// Named icons (resolved to: assets/icons/{name}.svg)
IconSource::Named("search".to_string())
IconSource::Named("home".to_string())
IconSource::Named("settings".to_string())

// Use in components
Button::new("btn-search", "Search")
    .icon(IconSource::Named("search".to_string()))

SidebarItem::new("dashboard", "Dashboard")
    .with_icon(IconSource::Named("home".to_string()))

Icon::new("arrow-up")
    .size(px(24.0))
    .color(theme.tokens.primary)
```

#### Custom Icon Paths

For custom or one-off icons, use direct file paths:

```rust
// Direct file path
IconSource::FilePath("assets/custom/my-icon.svg".into())

// Absolute path
IconSource::FilePath("/path/to/icon.svg".into())

// The library automatically detects paths (contains '/' or ends with '.svg')
Icon::new("assets/custom/logo.svg")  // Treated as file path
Icon::new("search")                  // Treated as named icon
```

### Icon Requirements

Your icon SVG files should:

- Use `stroke="currentColor"` to inherit color from the component
- Have a consistent viewBox (typically `0 0 24 24`)
- Be optimized for performance

Example icon SVG:
```xml
<svg xmlns="http://www.w3.org/2000/svg"
     width="24" height="24"
     viewBox="0 0 24 24"
     fill="none"
     stroke="currentColor"
     stroke-width="2"
     stroke-linecap="round"
     stroke-linejoin="round">
  <!-- icon paths -->
</svg>
```

### Recommended Icon Sets

- **[Lucide Icons](https://lucide.dev/)** - Beautiful, consistent icons (3,000+)
- **[Heroicons](https://heroicons.com/)** - Hand-crafted by Tailwind CSS team
- **[Feather Icons](https://feathericons.com/)** - Simply beautiful open source icons
- **[Phosphor Icons](https://phosphoricons.com/)** - Flexible icon family

### Icon Bundle Size

By not bundling icons, fc-ui keeps its package size small (saves ~3,274 icon files). This allows you to:

- ✓ Include only the icons you actually use
- ✓ Choose your preferred icon set
- ✓ Update icons independently from the library
- ✓ Keep your application bundle optimized

### Icon Customization

The Icon component now supports advanced styling and transformations:

#### Named Icon Sizes

Use semantic size names instead of pixel values:

```rust
use fc_ui::prelude::*;

Icon::new("search")
    .size(IconSize::XSmall)   // 12px
    .size(IconSize::Small)    // 14px
    .size(IconSize::Medium)   // 16px (default)
    .size(IconSize::Large)    // 24px
    .size(IconSize::Custom(px(32.0)))  // Custom size

// Backward compatible - Pixels still work:
Icon::new("search").size(px(20.0))  // Auto-converts to Custom
```

#### Full GPUI Styling Support

Icons now implement the `Styled` trait, allowing all GPUI styling methods:

```rust
Icon::new("star")
    .size(IconSize::Large)
    .p_2()                    // Padding
    .bg(gpui::blue())         // Background color
    .rounded_md()             // Rounded corners
    .border_1()               // Border
    .border_color(gpui::gray())
```

#### Icon Rotation

Perfect for loading spinners, directional arrows, and animated icons:

```rust
use gpui::Radians;

// Rotate icon 90 degrees
Icon::new("arrow-right")
    .rotate(Radians::from_degrees(90.0))

// Animated loading spinner
Icon::new("loader")
    .rotate(Radians::TAU * progress)  // Animate with state
```

#### Clickable Icons

Icons support built-in click handlers:

```rust
Icon::new("close")
    .clickable(true)
    .on_click(|window, cx| {
        // Handle click
    })
    .size(IconSize::Large)
```

## Advanced Features

### Resizable Panels

```rust
use fc_ui::components::resizable::*;

h_resizable("layout", resizable_state)
    .child(resizable_panel().child(sidebar))
    .child(resizable_panel().child(main_content))
```

### Form Validation

```rust
// Input with validation
let input_state = cx.new(|cx| InputState::new(cx)
    .with_validation_rules(ValidationRules {
        required: true,
        min_length: Some(3),
        max_length: Some(50),
        pattern: Some(regex!("^[a-zA-Z0-9]+$")),
    }));

Input::new(&input_state)
    .placeholder("Username")
    .on_blur(|_input, _window, cx| {
        // Trigger validation on blur
        cx.notify();
    })
```

### Drag and Drop

```rust
use fc_ui::components::drag_drop::*;

Draggable::new("item-1")
    .child(div().child("Drag me"))
    .on_drag_start(|data, _window, _cx| {
        println!("Started dragging: {:?}", data);
    })

DropZone::new("drop-zone")
    .child(div().child("Drop here"))
    .on_drop(|dropped_data, _window, cx| {
        println!("Dropped: {:?}", dropped_data);
        // Handle the drop
    })
```

## Examples

The library includes 140+ example applications demonstrating all components and features.

### Featured Examples

```bash
# Comprehensive demo with all components
just run-example demo

# Feature showcase: charts, effects, and overlays (needs the `qrcode` feature)
just run-example components_showcase --features qrcode

# IDE-style tree + list navigation panel
just run-example tree_list_demo

# File explorer with tree navigation
just run-example file_tree_demo
```

### Component Demos

```bash
# Input & Forms
just run-example input_demo
just run-example input_validation
just run-example password_test
just run-example search_input_demo
just run-example color_picker_demo
just run-example date_picker_demo
just run-example combobox_demo

# Navigation
just run-example sidebar_demo
just run-example tabs_demo
just run-example menu_demo
just run-example toolbar_demo
just run-example app_menu_demo
just run-example status_bar_demo
just run-example navigation_menu_demo

# Display
just run-example data_table_demo
just run-example card_demo
just run-example accordion_demo
just run-example progress_demo
just run-example text_demo

# Overlays
just run-example overlays_demo
just run-example command_palette_demo

# Advanced
just run-example editor_demo --features editor,editor-languages
just run-example drag_drop_demo
just run-example animations_demo
just run-example transitions_demo
just run-example virtual_list_demo

# Layout
just run-example layout_demo
just run-example complex_layout_demo
just run-example scroll_test

# Icons & Assets
just run-example icon_showcase
just run-example keyboard_shortcuts_demo

# Trees & Lists
just run-example tree_list_demo
just run-example tree_performance_demo
```

To see all available examples:
```bash
just list-examples
```

## Architecture

fc-ui is a single-crate, capability-oriented modular monolith. Canonical source ownership lives under `src/capabilities/` across foundation, layout, motion, primitives, scroll, overlays, controls, navigation, data, content, editor, media, and effects. Generic composition belongs to `layout`; scrolling and virtualization belong to `scroll`. Existing public paths such as `components`, `display`, `charts`, `navigation`, and `overlays` remain compatibility facades, so downstream imports and the root prelude stay stable.

The architecture follows these key principles:

- **Capability ownership** with automatically checked dependency direction
- **Entity-based state management** for complex interactive components
- **Immutable configuration** using the builder pattern
- **Type-safe APIs** with comprehensive Rust types
- **Performance-first** with efficient rendering and minimal allocations
- **Accessible** with proper ARIA labels and keyboard navigation

### Further Reading

Repository documents that go deeper than this README:

- [CAPABILITY_ARCHITECTURE.md](CAPABILITY_ARCHITECTURE.md) — capability boundaries and the checked dependency matrix
- [CONTRIBUTING.md](CONTRIBUTING.md) — development workflow and the Cargo compatibility contract
- [LAYOUT_GUIDE.md](LAYOUT_GUIDE.md) and [LAYOUT_QUICK_REFERENCE.md](LAYOUT_QUICK_REFERENCE.md) — layout primitives
- [ROADMAP.md](ROADMAP.md) — planned and shipped work
- [CHANGELOG.md](CHANGELOG.md) — release history
- [GAP_ANALYSIS.md](GAP_ANALYSIS.md), [COMPONENT_REVIEW.md](COMPONENT_REVIEW.md), [EDITOR_REFACTOR.md](EDITOR_REFACTOR.md) — historical analysis and refactor notes

## Contributing

We welcome contributions from the community! Whether you're fixing bugs, adding features, or improving documentation, your help is appreciated.

### Quick Start

1. **Read the [Contributing Guidelines](CONTRIBUTING.md)** for detailed information
2. **Check existing [issues](https://github.com/freefcw/fc-ui/issues)** and [pull requests](https://github.com/freefcw/fc-ui/pulls)
3. **Fork the repository** and create your feature branch
4. **Follow our coding guidelines** and add tests
5. **Submit a pull request** using our template

### Reporting Issues

- **Bug Reports**: Use our [bug report template](.github/ISSUE_TEMPLATE/bug_report.md)
- **Feature Requests**: Use our [feature request template](.github/ISSUE_TEMPLATE/feature_request.md)
- **Questions**: Start a [discussion](https://github.com/freefcw/fc-ui/discussions)

### Development Guidelines

- Follow Rust best practices and idioms
- Use `just fmt` for formatting and `just clippy` for linting
- Write tests for new functionality
- Update documentation and examples
- Ensure all examples compile and run

For detailed guidelines, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Acknowledgments

This project wouldn't be possible without the amazing work of:

- **[Zed Industries](https://zed.dev/)** - For creating [GPUI](https://github.com/zed-industries/zed), the powerful GPU-accelerated UI framework that powers the Zed editor and makes fc-ui possible
- **[Lucide Icons](https://lucide.dev/)** - For providing the beautiful, consistent icon set used throughout the component library
- **[shadcn/ui](https://ui.shadcn.com/)** - For the design inspiration and component patterns

Special thanks to the Zed team for open-sourcing GPUI and making it available for building desktop applications in Rust.

## License

MIT License - see LICENSE file for details.

---

Built with ❤️ using GPUI and inspired by shadcn/ui
