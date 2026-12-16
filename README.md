# kutility

> **Status: active — library, no releases.**
>
> kutility is a Rust library consumed from source by other Game Hacking Dojo
> projects. There are no releases, no binaries to download, and it is not
> published on crates.io.

Reusable helper functions for Rust applications, with first-class support for
GTK4 desktop apps.

`kutility` collects the small, repetitive code that otherwise gets rewritten in
every project — hex formatting, colour arithmetic, file-size rendering,
config-directory discovery, clipboard copies, worker threads, message dialogs —
and gives each one a single home. Nothing in it knows about the application
using it: paths, names, sizes, colours and labels are always arguments.

## Contents

- [Install](#install)
- [Features](#features)
- [Modules](#modules)
- [Design rules](#design-rules)
- [Platforms](#platforms)
- [Consumers](#consumers)
- [License](#license)

## Install

kutility is used as a source dependency (sibling working tree or git
dependency), not as a released crate:

```toml
[dependencies]
kutility = { path = "../kutility", features = ["gtk", "fs", "misc"] }
```

Or take everything:

```toml
kutility = { path = "../kutility", features = ["all"] }
```

Using `default-features = false` with no features compiles the library with no
dependencies at all, which is useful for a build that only wants one module
later.

## Features

Each feature pulls in exactly the dependencies its module needs, so an
application that only wants hex helpers does not build GTK.

| Feature  | Module     | Brings in              | Provides |
|----------|------------|------------------------|----------|
| `bytes`  | `bytes`    | —                      | hex encode/decode, address parsing, hexdumps |
| `colour` | `colour`   | — (GTK only if `gtk`)  | RGB/HSL conversion, hex strings, blending, WCAG contrast |
| `consts` | `consts`   | —                      | SI and IEC memory-size constants |
| `fs`     | `fs`       | `walkdir`              | path classification, sizes, listing, config/cache dirs |
| `fonts`  | `fonts`    | `zstd`, `tar`, `gtk`   | unpacking a bundled font archive, fontconfig/Pango registration |
| `gtk`    | `gtk`, `about` | `gtk4`, `crossbeam`, `webbrowser`, platform GTK extensions | widgets, dialogs, images, icons, channels, an About window |
| `misc`   | `misc`     | `libc`, `consts`       | durations, byte sizes, string previews, filename safety, versions |
| `threads`| `threads`  | `crossbeam`            | channels, worker threads, panic-proof tasks, busy flags |
| `update` | `update`   | `reqwest`, `serde_json`| release checking, downloads, self-replacement |

`all` enables every feature.

Modules are re-exported at the crate root, so both spellings work:

```rust
use kutility::bytes::hex_pretty;
use kutility::hex_pretty;      // same function
```

## Modules

### `bytes`

```rust
use kutility::bytes;

assert_eq!(bytes::bytes_to_hex(&[0xDE, 0xAD]), "DEAD");
assert_eq!(bytes::hex_pretty(&[0xDE, 0xAD]), "DE AD");
assert_eq!(bytes::parse_hex("0xDE AD").unwrap(), vec![0xDE, 0xAD]);
assert_eq!(bytes::parse_u64("0x7FF6ABCD"), Some(0x7FF6ABCD));
assert_eq!(bytes::format_hex(0xDEADBEEF, 8, 4), "DEAD BEEF");

for line in bytes::hexdump(&buffer, base_address) {
  println!("{line}");
}
```

Hex text is always uppercase, `0x` is accepted on input and never emitted on
output, and a dump line carries the absolute address of its first byte.

### `colour`

A typed form and a string-in/string-out form of the same arithmetic:

```rust
use kutility::colour::{self, Rgb};

let accent = Rgb::new(0x8C, 0x18, 0x2C);
let (h, s, l) = accent.to_hsl();
assert_eq!(Rgb::from_hsl(h, s, l), accent);

let hover = accent.lighten(0.08);
let muted = accent.blend(Rgb::WHITE, 0.25);
let readable = accent.ensure_contrast(Rgb::BLACK, 4.5);

// The same operations on hex strings:
let hover = colour::lighten("#8C182C", 0.08);
let mixed = colour::blend("#8C182C", "#FFFFFF", 0.25);
let fixed = colour::ensure_contrast("#8C182C", "#000000", 4.5);
```

`Rgb::to_rgba` / `Rgb::from_rgba` bridge to GTK's `gdk::RGBA` when the `gtk`
feature is on.

### `consts`

```rust
use kutility::consts::mem_size;

let one_megabyte = mem_size::MB;    // 1_000_000
let one_mebibyte = mem_size::MIB;   // 1_048_576
```

### `fs`

```rust
use kutility::fs::FileDir;

let config = FileDir::config_dir()?;          // followed by app name
let cache = FileDir::cache_dir("myapp")?;      // not created
let created = FileDir::ensure_dir(cache.join("fonts"))?;
let total = FileDir::size(&created, false, true)?;
let entries = FileDir::path_list(&created)?;
let kind = FileDir::what("photo.png")?;
FileDir::del_path("old.tmp")?;
```

Config and cache directories follow each platform's convention
(`XDG_CONFIG_HOME`/`XDG_CACHE_HOME`, `LOCALAPPDATA`, `~/Library/...`).

### `fonts`

```rust
static FONTS: &[u8] = include_bytes!("../res/fonts/fonts.tar.zst");

let dir = kutility::FileDir::cache_dir("myapp")?.join("fonts");
kutility::fonts::extract_bundle(FONTS, &dir, ".extracted")?;

#[cfg(not(target_os = "windows"))]
kutility::fonts::register_with_fontconfig(&dir, conf_dir, "90-myapp.conf")?;

#[cfg(target_os = "windows")]
kutility::fonts::register_with_pango(&window, &dir)?;
```

The archive is a zstd-compressed tar; the marker file is written last, so an
interrupted extraction is retried rather than mistaken for success.

### `gtk`

Everything that touches a widget lives behind the `gtk` feature. Functions take
what they need and return `Result`/`bool` instead of panicking.

```rust
use kutility::gtk::{GTKutility, bridge_channel, ChMsg};

GTKutility::copy_text("copied value");
GTKutility::open_folder(&config_dir)?;
GTKutility::install_symbolic_icon("myapp-symbolic", SVG, icon_root);
GTKutility::toast(&window, "Saved", 2.0);
GTKutility::msg_box(&window, UIMessage::new("Title", "Message"));

let image = GTKutility::bytes_2_svg(SVG, 24);
let texture = GTKutility::bytes_2_texture(&png, 64, 64);

let source = bridge_channel(rx, Duration::from_millis(100), move |msg| match msg {
  ChMsg::Data(value) => { handle(value); glib::ControlFlow::Continue }
  ChMsg::Tick => glib::ControlFlow::Continue,
  ChMsg::Closed => glib::ControlFlow::Break,
});
```

`bridge_channel` is the single place a channel is turned into GTK work: it
drains the queue each tick, calls the handler once per message, then once with
`Tick`. Never give one receiver to two bridges — they would steal each other's
messages.

The same feature provides `AboutInfo` + `about_window`, which build a complete
About dialog from plain data:

```rust
let about = kutility::AboutInfo::new("My App", "1.2.3")
  .description("Does one thing well.")
  .app_icon(APP_ICON)
  .link("web-browser-symbolic", "Website", "https://example.com")
  .copyright("© 2026 Example")
  .license("GPL-3.0");

kutility::about_window(&window, &about);
```

Widget tests that must run on one initialised GTK thread use `run_gtk`.

### `misc`

```rust
use kutility::misc;

assert_eq!(misc::format_bytes(1_500), "1.5 KB");
assert_eq!(misc::format_speed(1_500_000.0), "1.5 MB/s");
assert_eq!(misc::format_duration_short(9_000.0), "2h 30m");
assert_eq!(misc::format_count(1_234_567), "1,234,567");
assert_eq!(misc::format_percent(0.125), "12.5%");
assert_eq!(misc::truncate_preview("a long label", 8), "a long …");

let name = misc::sanitize_filename("my scan: 01", 50, "scan");
assert_eq!(name, "my_scan__01");

misc::version_cmp("1.2.9", "1.2.10");   // Ordering::Less
misc::Misc::is_elevated();              // Windows + Linux
misc::Misc::calculate_speed(bytes, elapsed);
```

`truncate_preview` counts characters, never bytes, so a multi-byte character is
never split. `sanitize_filename` takes its fallback from the caller.

### `threads`

```rust
use kutility::threads::{BusyGuard, spawn_worker, UniCh, UniChannel};

let worker = spawn_worker("refresh");
worker.send(Box::new(move || { /* runs in order, panic-proof */ }));

let busy = AtomicBool::new(false);
{
  let _guard = BusyGuard::set(&busy);   // cleared on drop, even on panic
}
```

`spawn_worker` runs each task under `catch_unwind`, so one bad task cannot kill
the thread. `UniCh` and friends are the bounded/unbounded channel wrappers the
applications use for their UI bridges.

### `update`

```rust
use kutility::update::Update;

if Update::check_for_update("https://api.example.com/releases/latest")? {
  let file = Update::download_latest_version("myapp", url)?;
  Update::swap_files(&file)?;
  Update::restart_program()?;
}
```

Release checking compares dotted numeric versions and tolerates a leading `v`.

## Design rules

1. **Nothing is hardcoded.** Directory names, application names, file names,
   colours, sizes, labels and URLs are parameters. A function that needs a
   policy decision returns the decision to the caller (for example
   `sanitize_filename`'s fallback, or `open_folder`'s `Result`).
2. **One owner per behaviour.** A helper exists once. Call sites reuse it with
   parameters instead of carrying their own copy, so `rg <name>` shows one
   definition and many callers.
3. **No silent panics.** Parsing returns `Result`/`Option`; malformed input
   degrades (`Rgb::parse_hex` gives black) or reports an error. UI functions
   return `bool`/`Result` rather than unwrapping a display.
4. **Failures name the path.** Filesystem and process errors include the path
   or URL that failed, not just the OS error.
5. **Features are honest.** Enabling a feature builds what it documents;
   disabling everything builds nothing but the crate.

## Platforms

| Area | Linux | Windows | macOS |
|------|-------|---------|-------|
| `bytes`, `colour`, `consts`, `misc`, `threads` | yes | yes | yes |
| `fs` | XDG | `LOCALAPPDATA` | `~/Library` |
| `fonts` | fontconfig | Pango/DirectWrite | fontconfig |
| `gtk` | GTK4 | GTK4 + `gdk4-win32` | GTK4 |
| `update` | yes | yes | yes |

Wine-hosted Windows targets behave as Windows: the platform-specific code is
chosen by the target the binary is built for.

## Consumers

kutility is a shared dependency across GHD projects (no releases of its own):

- **[Muramasa](https://github.com/GameHackingDojo/muramasa)** — GTK4 reverse-engineering/debugging workbench; depends on kutility (`all`).
- **[black_box](https://github.com/GameHackingDojo/black_box)** — reverse-engineering library used by Muramasa; depends on kutility (`consts` only).
- **ShinKrypt** — encryption tool (`all`).
- **Kownloader** — download manager (`gtk`, `fs`, `misc`, `threads`, `update`,
  `consts`).

## License

GPL-3.0-or-later (GPLv3+). See [LICENSE](LICENSE).
