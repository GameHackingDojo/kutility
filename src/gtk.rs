use gtk::prelude::*;
use gtk4::{self as gtk};
use gtk::glib::subclass::prelude::ObjectSubclassIsExt;

#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
pub struct RectSize {
  pub w: i32,
  pub h: i32,
}

#[allow(dead_code)]
impl RectSize {
  pub fn new(w: i32, h: i32) -> Self { return Self { w, h } }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct UiConsts {
  pub ipad: i32,
  pub upad: u32,
  pub margin: i32,
}
#[allow(dead_code)]
pub static CONSTS: std::sync::LazyLock<UiConsts> = std::sync::LazyLock::new(|| UiConsts { ipad: 10, upad: 10, margin: 20 });

impl Default for UiConsts {
  fn default() -> Self { Self { ipad: 10, upad: 10, margin: 20 } }
}
#[allow(dead_code)]
pub trait MarginAll {
  /// Set all four margins (start, end, top, bottom) to the same value.
  fn set_margin_all(&self, margin: i32);
}

// 2) Implement it for every type that implements `IsA<Widget>`
impl<T: IsA<gtk::Widget>> MarginAll for T {
  fn set_margin_all(&self, margin: i32) {
    self.set_margin_start(margin);
    self.set_margin_end(margin);
    self.set_margin_top(margin);
    self.set_margin_bottom(margin);
  }
}

#[derive(Clone, Default)]
pub struct UIMessage {
  title: String,
  msg: String,
  btns: Option<(Vec<MsgBtn>, crossbeam::channel::Sender<String>)>,
  default_button: Option<i32>,
  cancel_button: Option<i32>,
}

impl UIMessage {
  pub fn new(title: impl Into<String>, msg: impl Into<String>) -> Self {
    return Self { title: title.into(), msg: msg.into(), btns: None, default_button: None, cancel_button: None }
  }

  pub fn title(&self) -> String { self.title.clone() }
  pub fn msg(&self) -> String { self.msg.clone() }
  pub fn btns(&self) -> Option<(Vec<MsgBtn>, crossbeam::channel::Sender<String>)> { self.btns.clone() }

  pub fn set_title(&mut self, title: impl Into<String>) { self.title = title.into() }
  pub fn set_msg(&mut self, msg: impl Into<String>) { self.msg = msg.into() }
  pub fn set_btns(&mut self, btns: Option<(Vec<MsgBtn>, crossbeam::channel::Sender<String>)>) { self.btns = btns }

  /// Which button Enter activates.  `None` keeps the first button.
  pub fn set_default_button(&mut self, index: i32) { self.default_button = Some(index); }

  /// Which button Escape activates.  `None` keeps the last button.
  pub fn set_cancel_button(&mut self, index: i32) { self.cancel_button = Some(index); }
}

#[allow(dead_code)]
/// Message box button info
#[derive(Clone)]
pub struct MsgBtn {
  label: String,
  tooltip: String,
}

impl Default for MsgBtn {
  fn default() -> Self { Self { label: String::from("Ok"), tooltip: Default::default() } }
}

#[allow(dead_code)]
impl MsgBtn {
  pub fn new(label: impl AsRef<str>) -> Self { Self { label: label.as_ref().to_string(), tooltip: Default::default() } }
  pub fn new_t(label: impl AsRef<str>, tooltip: impl AsRef<str>) -> Self { Self { label: label.as_ref().to_string(), tooltip: tooltip.as_ref().to_string() } }

  pub fn label(&self) -> String { self.label.clone() }
  pub fn tooltip(&self) -> String { self.tooltip.clone() }
  pub fn set_label(&mut self, label: impl AsRef<str>) { self.label = label.as_ref().to_string(); }
  pub fn set_tooltip(&mut self, tooltip: impl AsRef<str>) { self.tooltip = tooltip.as_ref().to_string(); }
}

/// The toast card's look: a translucent theme surface with the accent rim.
///
/// The window behind it is fully transparent, so a rounded card is what the
/// desktop sees — no square window corners. Colours are the theme's custom
/// properties, the same vocabulary `about.rs` uses, so every consumer of
/// kutility's GTK helpers gets the host application's accent and background for
/// free and no application-specific value enters this crate.
const TOAST_CSS: &str = "
window.kt-toast {
  background: none;
}
.kt-toast-body {
  background-color: alpha(var(--bg-main), 0.86);
  border: 1px solid var(--accent);
  border-radius: 12px;
  box-shadow: 0 4px 16px alpha(black, 0.35);
  padding: 14px 18px;
}
.kt-toast-title {
  font-weight: 600;
}
";

thread_local! {
  /// The toast currently on screen, so the next one can dismiss it.
  static ACTIVE_TOAST: std::cell::RefCell<Option<gtk::Window>> = const { std::cell::RefCell::new(None) };
  /// What to tell the user after a copy, installed by the host application.
  static COPY_NOTIFIER: std::cell::RefCell<Option<Box<dyn Fn(&str)>>> = const { std::cell::RefCell::new(None) };
}

/// Announce every successful copy through `notify`, which is handed the copied
/// text.
///
/// The clipboard owner calls this internally, so a copy site cannot forget to
/// say it copied and a future one needs no wiring at all. The wording belongs to
/// the application, hence a callback rather than a message here.
pub fn set_copy_notifier(notify: impl Fn(&str) + 'static) {
  COPY_NOTIFIER.with(|slot| *slot.borrow_mut() = Some(Box::new(notify)));
}

pub fn clear_thread_state() {
  let toast = ACTIVE_TOAST.try_with(|slot| slot.borrow_mut().take()).ok().flatten();
  let notifier = COPY_NOTIFIER.try_with(|slot| slot.borrow_mut().take()).ok().flatten();
  drop(notifier);
  drop(toast);
}

fn announce_copy(text: &str) {
  let _ = COPY_NOTIFIER.try_with(|slot| {
    if let Some(notify) = slot.borrow().as_ref() {
      notify(text);
    }
  });
}

/// Install [`TOAST_CSS`] once for the display, the same one-shot pattern the
/// About window uses.
fn install_toast_css() {
  static ONCE: std::sync::Once = std::sync::Once::new();
  ONCE.call_once(|| {
    let Some(display) = gtk::gdk::Display::default() else {
      return;
    };
    let provider = gtk::CssProvider::new();
    provider.load_from_string(TOAST_CSS);
    gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
  });
}

pub struct GTKutility;
#[allow(dead_code)]
impl GTKutility {
  #[cfg(target_os = "windows")]
  pub fn monitor_info(window: &gtk::ApplicationWindow) -> Result<gtk::gdk::Monitor, Box<dyn std::error::Error>> {
    let display = gtk::prelude::WidgetExt::display(window);

    // If you need the monitor (screen) informations
    if let Some(monitor) = display.monitor_at_surface(&window.surface().unwrap()) { Ok(monitor) } else { Err("Failed to get monitor info".into()) }
  }

  #[cfg(target_os = "windows")]
  pub fn get_window_dimensions(hwnd: windows::Win32::Foundation::HWND) -> Option<(i32, i32)> {
    use windows::Win32::Foundation::RECT;
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };

    unsafe { if windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rect).is_ok() { Some((rect.right - rect.left, rect.bottom - rect.top)) } else { None } }
  }

  #[cfg(target_os = "windows")]
  fn get_hwnd(window: &gtk::Window) -> Option<windows::Win32::Foundation::HWND> {
    // Get the GDK surface

    use gtk::{glib::object::{Cast, ObjectExt}, prelude::NativeExt};
    let surface = window.surface()?;

    // Check if this is a Win32 surface (Windows platform)
    if !surface.is::<gdk4_win32::Win32Surface>() {
      return None;
    }

    // Downcast to Win32Surface
    let win32_surface = surface.downcast::<gdk4_win32::Win32Surface>().ok()?;

    // Conversion from gdk4_win32::HWND to *mut HWND__
    let hwnd_isize = win32_surface.handle().0;
    Some(windows::Win32::Foundation::HWND(hwnd_isize))
  }

  #[cfg(target_os = "windows")]
  pub fn centre_to_screen(window: &gtk::ApplicationWindow) -> Result<(), Box<dyn std::error::Error>> {
    use gtk::gdk::prelude::MonitorExt;

    let monitor = Self::monitor_info(window)?;
    let monitor_x = monitor.geometry().x();
    let monitor_y = monitor.geometry().y();
    let monitor_w = monitor.geometry().width();
    let monitor_h = monitor.geometry().height();
    let scale = monitor.scale();

    use gtk::prelude::Cast;
    if let Some(hwnd) = Self::get_hwnd(window.upcast_ref()) {
      unsafe {
        if let Some(win_dim) = Self::get_window_dimensions(hwnd) {
          let new_x = monitor_x + ((monitor_w - win_dim.0) as f64 / 2.0 * scale) as i32;
          let new_y = monitor_y + ((monitor_h - win_dim.1) as f64 / 2.0 * scale) as i32;

          windows::Win32::UI::WindowsAndMessaging::SetWindowPos(hwnd, Some(windows::Win32::UI::WindowsAndMessaging::HWND_TOP), new_x, new_y, 0, 0, windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE).ok();
        }
      };
    }

    Ok(())
  }

  /// Centre `child` over `parent` from their real Win32 window rects.
  ///
  /// GtkAlertDialog normally lets the platform place its transient window, and
  /// the Win32 backend derives that from GDK's cached surface position. On
  /// multi-monitor / mixed-DPI setups that drifts far enough that the box can
  /// land on the screen instead of over the window that owns it. Reading the
  /// HWND rects directly is immune to the caching.
  #[cfg(target_os = "windows")]
  fn centre_over_window(child: &gtk::Window, parent: &gtk::Window) {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, SetWindowPos, HWND_TOP, SWP_NOSIZE};

    if let (Some(ch), Some(ph)) = (Self::get_hwnd(child), Self::get_hwnd(parent)) {
      unsafe {
        let mut pr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let mut cr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if GetWindowRect(ph, &mut pr).is_ok() && GetWindowRect(ch, &mut cr).is_ok() {
          let cw = cr.right - cr.left;
          let chh = cr.bottom - cr.top;
          let x = pr.left + ((pr.right - pr.left) - cw) / 2;
          let y = pr.top + ((pr.bottom - pr.top) - chh) / 2;
          let _ = SetWindowPos(ch, Some(HWND_TOP), x, y, 0, 0, SWP_NOSIZE);
        }
      }
    }
  }

  fn toplevel_windows() -> Vec<gtk::Window> {
    gtk::Window::list_toplevels()
      .into_iter()
      .filter_map(|t| t.downcast::<gtk::Window>().ok())
      .collect()
  }

  fn raise_new_modal_window(before: &[gtk::Window]) {
    for w in Self::toplevel_windows() {
      if w.is_visible() && w.is_modal() && !before.iter().any(|old| old == &w) {
        w.present();
      }
    }
  }

  /// Snapshot the windows currently transient for `parent`.
  #[cfg(target_os = "windows")]
  fn transient_children(parent: &gtk::Window) -> Vec<gtk::Window> {
    use gtk::prelude::*;
    gtk::Window::list_toplevels()
      .into_iter()
      .filter_map(|t| t.downcast::<gtk::Window>().ok())
      .filter(|w| w.transient_for().as_ref() == Some(parent))
      .collect()
  }

  /// Centre only the transient children of `parent` that are not in `before`
  /// (the dialog just opened). Existing child windows are left untouched.
  #[cfg(target_os = "windows")]
  fn centre_new_transient_children(parent: &gtk::Window, before: &[gtk::Window]) {
    use gtk::prelude::*;
    for toplevel in gtk::Window::list_toplevels() {
      if let Ok(child) = toplevel.downcast::<gtk::Window>() {
        if child.transient_for().as_ref() == Some(parent) && !before.iter().any(|w| *w == child) {
          Self::centre_over_window(&child, parent);
        }
      }
    }
  }

  // pub fn msg_box(window: &gtk::ApplicationWindow, title: impl AsRef<str>, message: impl AsRef<str>, sender: Option<std::sync::mpsc::Sender<String>>, buttons: Option<Vec<MsgBtn>>) {
  pub fn msg_box(window: &impl IsA<gtk::Window>, ui_message: UIMessage) {
    Self::msg_box_then(window, ui_message, || {});
  }

  /// AlertDialog variant that runs `on_response` when the user picks a button.
  /// Use this when the caller would otherwise close the parent window right
  /// after showing the box: closing the parent while the modal AlertDialog is
  /// still presented orphans it into an invisible input-grab that freezes the UI.
  pub fn msg_box_then(window: &impl IsA<gtk::Window>, ui_message: UIMessage, on_response: impl FnOnce() + 'static) {
    let (btn_lbls, sender) = ui_message.btns.unwrap_or_else(|| (vec![MsgBtn::default()], crossbeam::channel::unbounded::<String>().0));
    let mut labels: Vec<String> = btn_lbls.iter().map(|b| b.label.clone()).collect();
    if labels.is_empty() {
      labels.push(MsgBtn::default().label);
    }
    let label_refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();

    let alert = gtk::AlertDialog::builder()
      .modal(true)
      .message(&ui_message.title)
      .detail(&ui_message.msg)
      .buttons(label_refs.as_slice())
      .default_button(ui_message.default_button.unwrap_or(0))
      .cancel_button(ui_message.cancel_button.unwrap_or((label_refs.len() - 1) as i32))
      .build();

    // Snapshot existing transient windows *before* the dialog appears, so the
    // centring timeout only moves the dialog we just opened. Re-centring every
    // transient child would yank all the user's open child windows to the
    // middle of the parent.
    #[cfg(target_os = "windows")]
    let existing_children = {
      use gtk::prelude::Cast;
      Self::transient_children(window.upcast_ref::<gtk::Window>())
    };
    let before_modal = Self::toplevel_windows();
    let raise_source = std::rc::Rc::new(std::cell::RefCell::new(None::<gtk::glib::SourceId>));
    *raise_source.borrow_mut() = Some(gtk::glib::timeout_add_local(
      std::time::Duration::from_millis(80),
      move || {
        Self::raise_new_modal_window(&before_modal);
        gtk::glib::ControlFlow::Continue
      },
    ));
    let raise_source_cb = raise_source.clone();

    alert.choose(Some(window), None::<&gtk::gio::Cancellable>, move |res| {
      if let Some(id) = raise_source_cb.borrow_mut().take() {
        id.remove();
      }
      if let Ok(idx) = res {
        let _ = sender.send(labels[idx as usize].clone());
        on_response();
      }
    });

    // GtkAlertDialog presents its internal dialog synchronously, but its final
    // size is only known after the first layout pass, so nudge the centring
    // onto a short timeout and read the settled window rects there.
    #[cfg(target_os = "windows")]
    {
      use gtk::prelude::Cast;
      let parent = window.upcast_ref::<gtk::Window>().clone();
      gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(25), move || {
        Self::centre_new_transient_children(&parent, &existing_children);
      });
    }
  }

  /// Show a short-lived toast notification carrying only a body.
  ///
  /// Closes after `duration_secs` seconds and does not block user interaction.
  /// A wrapper over [`Self::toast_message`] so there is one toast implementation
  /// whether the caller has a title for the message or not.
  pub fn toast(window: &impl IsA<gtk::Window>, message: impl AsRef<str>, duration_secs: f64) {
    Self::toast_message(window, UIMessage::new("", message.as_ref()), duration_secs);
  }

  /// Show a short-lived toast notification with an optional title.
  ///
  /// The visible surface is a translucent theme-background card with an accent
  /// rim, inside a fully transparent window, so the rounded corners and the
  /// shadow are the only thing that meets the desktop. Only one toast exists at
  /// a time: a new one closes the previous, because undecorated transient
  /// windows are placed by the compositor and would otherwise stack on the same
  /// spot, hiding every message but the newest.
  pub fn toast_message(window: &impl IsA<gtk::Window>, message: UIMessage, duration_secs: f64) {
    install_toast_css();

    let popup = gtk::Window::builder()
      .transient_for(window)
      .modal(false)
      .decorated(false)
      .resizable(false)
      .can_focus(false)
      .default_width(360)
      .build();
    popup.add_css_class("kt-toast");

    let frame = gtk::Box::new(gtk::Orientation::Vertical, 6);
    frame.add_css_class("kt-toast-body");
    // Inset for the drop shadow: a box shadow is clipped at the window's
    // surface, and the transparent gutter is what lets it render outside the
    // rounded card.
    frame.set_margin_all(16);

    let title = message.title();
    if !title.is_empty() {
      let label = gtk::Label::new(Some(&title));
      label.add_css_class("kt-toast-title");
      label.set_xalign(0.0);
      label.set_wrap(true);
      label.set_max_width_chars(52);
      frame.append(&label);
    }
    let body = message.msg();
    if !body.is_empty() {
      let label = gtk::Label::new(Some(&body));
      label.set_xalign(0.0);
      label.set_wrap(true);
      label.set_max_width_chars(52);
      frame.append(&label);
    }
    popup.set_child(Some(&frame));

    popup.connect_destroy(|window| {
      let _ = ACTIVE_TOAST.try_with(|active| {
        let mut current = active.borrow_mut();
        if current.as_ref().is_some_and(|shown| shown == window) {
          *current = None;
        }
      });
    });

    let previous = ACTIVE_TOAST.with(|active| active.borrow_mut().replace(popup.clone()));
    if let Some(previous) = previous {
      previous.close();
    }

    popup.present();

    let secs = if duration_secs > 0.0 { duration_secs } else { 3.0 };
    gtk::glib::timeout_add_local_once(std::time::Duration::from_secs_f64(secs), move || {
      popup.close();
    });
  }

  /// Copy `text` to the clipboard.
  ///
  /// One owner for every "copy this" button, so a call site never has to open
  /// a display, check it exists and remember to unwrap or skip. The copy is
  /// announced through the host's [`set_copy_notifier`] callback, so
  /// every copy confirms itself without the call site repeating the message.
  pub fn copy_text(text: impl AsRef<str>) {
    let text = text.as_ref();
    if let Some(display) = gtk::gdk::Display::default() {
      display.clipboard().set_text(text);
      announce_copy(text);
    }
  }

  /// Open a directory in the desktop's file manager, creating it first.
  ///
  /// Creating it is deliberate: the folders an application points at are
  /// usually empty on a fresh install, and opening a missing path shows an
  /// error that reads as the application being broken. The URI is built by
  /// `gio::File`, so a home path with spaces or non-ASCII characters still
  /// opens.
  pub fn open_folder(path: impl AsRef<std::path::Path>) -> Result<(), String> {
    let path = path.as_ref();
    std::fs::create_dir_all(path).map_err(|e| format!("could not create {}: {e}", path.display()))?;
    let uri = gtk::gio::File::for_path(path).uri();
    gtk::gio::AppInfo::launch_default_for_uri(&uri, gtk::gio::AppLaunchContext::NONE).map_err(|e| format!("could not open {}: {e} (the folder exists; your desktop has no handler for it)", path.display()))
  }

  /// Install an embedded SVG as a symbolic icon in the icon theme under `root`.
  ///
  /// A symbolic icon is a mask the theme paints with its foreground colour, so
  /// the asset carries no colour of its own and follows light and dark themes.
  /// Returns `false` when the file could not be written or there is no display;
  /// the caller decides what to show instead.
  pub fn install_symbolic_icon(name: &str, svg: &[u8], root: impl AsRef<std::path::Path>) -> bool {
    let Some(display) = gtk::gdk::Display::default() else { return false };
    let root = root.as_ref();
    let apps = root.join("hicolor").join("scalable").join("apps");
    if std::fs::create_dir_all(&apps).is_err() {
      return false;
    }

    let path = apps.join(format!("{name}.svg"));
    if std::fs::read(&path).ok().as_deref() != Some(svg) && std::fs::write(&path, svg).is_err() {
      return false;
    }

    let theme = gtk::IconTheme::for_display(&display);
    if !theme.search_path().iter().any(|entry| entry == &root) {
      theme.add_search_path(root);
    }
    true
  }

  // Function to create vertical buttons
  pub fn input_query(window: &gtk::ApplicationWindow, title: impl AsRef<str>, message: impl AsRef<str>, sender: std::sync::mpsc::Sender<String>) {
    use gtk::prelude::*;
    let consts = CONSTS.clone();

    // Build a new ApplicationWindow, but attach it to the same Application as the parent
    let win = gtk::ApplicationWindow::builder().transient_for(window).modal(true).resizable(true).title(title.as_ref()).default_width(400).default_height(120).build();

    let header = gtk::HeaderBar::builder().show_title_buttons(true).build();
    win.set_titlebar(Some(&header));

    // Layout grid with margins
    let grid = gtk::Grid::new();
    grid.set_row_spacing(consts.upad);
    grid.set_column_spacing(consts.upad);
    grid.set_margin_all(consts.margin);
    win.set_child(Some(&grid));

    let input = gtk::Entry::new();
    input.set_placeholder_text(Some(message.as_ref()));
    input.set_hexpand(true);

    grid.attach(&input, 0, 0, 2, 1);

    let win_c = win.clone();
    let input_c = input.clone();
    let ok_btn = gtk::Button::with_label("Ok");
    ok_btn.connect_clicked(move |_| {
      sender.send(input_c.text().into()).unwrap();
      win_c.set_visible(false)
    });

    grid.attach(&ok_btn, 0, 1, 1, 1);

    let win_c = win.clone();
    let cancel_btn = gtk::Button::with_label("Cancel");
    cancel_btn.connect_clicked(move |_| win_c.set_visible(false));

    grid.attach(&cancel_btn, 1, 1, 1, 1);

    win.present();
  }

  fn svg_ratio(svg_bytes: &[u8]) -> Option<f64> {
    let (w, h) = Self::img_natural_size(svg_bytes)?;
    if w <= 0 {
      return None;
    }
    Some(h as f64 / w as f64)
  }

  pub fn img_natural_size(img_bytes: &[u8]) -> Option<(i32, i32)> {
    let size = std::rc::Rc::new(std::cell::Cell::new(None::<(i32, i32)>));
    let loader = gtk::gdk_pixbuf::PixbufLoader::new();
    let size_signal = size.clone();
    loader.connect_size_prepared(move |loader, w, h| {
      size_signal.set(Some((w, h)));
      let probe_w = w.clamp(1, 8);
      let probe_h = ((probe_w as f64 * h as f64 / w.max(1) as f64).round() as i32).max(1);
      loader.set_size(probe_w, probe_h);
    });
    loader.write(img_bytes).ok()?;
    loader.close().ok()?;
    size.get().or_else(|| loader.pixbuf().map(|pixbuf| (pixbuf.width(), pixbuf.height())))
  }

  pub fn bytes_2_texture(img_bytes: &[u8], w: i32, h: i32) -> Option<gtk::gdk::Texture> {
    let w = w.max(1);
    let h = h.max(1);

    let loader = gtk::gdk_pixbuf::PixbufLoader::new();
    loader.set_size(w, h);
    loader.write(img_bytes).ok()?;
    loader.close().ok()?;
    let mut pixbuf = loader.pixbuf()?;
    if pixbuf.width() != w || pixbuf.height() != h {
      pixbuf = pixbuf.scale_simple(w, h, gtk::gdk_pixbuf::InterpType::Hyper)?;
    }

    let bytes = gtk::glib::Bytes::from(pixbuf.read_pixel_bytes().as_ref());
    let texture = gtk::gdk::MemoryTexture::new(pixbuf.width(), pixbuf.height(), gtk::gdk::MemoryFormat::R8g8b8a8, &bytes, pixbuf.rowstride() as usize);
    Some(texture.upcast())
  }

  pub fn bytes_2_svg(svg_bytes: &[u8], w: i32) -> Option<gtk::Image> {
    let ratio = Self::svg_ratio(svg_bytes)?;
    let h = (w as f64 * ratio).round() as i32;
    let texture = Self::bytes_2_texture(svg_bytes, w, h)?;

    let image = gtk::Image::from_paintable(Some(&texture));
    image.set_pixel_size(w);
    Some(image)
  }

  pub fn bytes_2_pic(img_bytes: &[u8], w: i32) -> gtk::Image {
    let bytes = gtk::glib::Bytes::from(&img_bytes);

    // Create a Pixbuf (raster image) from the bytes stream
    let stream = gtk::gio::MemoryInputStream::from_bytes(&bytes);
    let cancellable = None::<&gtk::gio::Cancellable>;
    let pixbuf = gtk::gdk_pixbuf::Pixbuf::from_stream(&stream, cancellable).unwrap();
    let bytes = gtk::glib::Bytes::from(pixbuf.read_pixel_bytes().as_ref());
    // Convert the Pixbuf to a Texture and create the Image
    let texture = gtk::gdk::MemoryTexture::new(
      pixbuf.width(),
      pixbuf.height(),
      gtk::gdk::MemoryFormat::R8g8b8a8,
      &bytes,
      pixbuf.rowstride() as usize,
    );

    let image = gtk::Image::from_paintable(Some(&texture));
    image.set_pixel_size(w); // Or use set_size_request(w, h)
    image
  }

  /// Make widget clickable
  pub fn make_wid_clickable(wid: &impl WidgetExt, link: impl AsRef<str>, revealer: Option<gtk::Revealer>) {
    let gesture = gtk::GestureClick::builder().button(0).build();

    let link_c = link.as_ref().to_string();
    let revealer_c = revealer.clone();
    let wid_c = wid.clone();
    gesture.connect_pressed(move |g, _, _, _| match g.current_button() {
      1 => {
        webbrowser::open(&link_c).unwrap();
      } // Left click
      3 => {
        // cb.borrow_mut().set_text(&link_c).unwrap();
        let display = wid_c.display();
        let clipboard = DisplayExt::clipboard(&display);
        clipboard.set_text(&link_c);

        if let Some(rev) = &revealer_c {
          rev.set_reveal_child(true);
        }

        let revealer_c_c = revealer_c.clone();
        gtk::glib::timeout_add_seconds_local(2, move || {
          // hide again
          if let Some(rev) = &revealer_c_c {
            rev.set_reveal_child(false);
          }
          gtk::glib::ControlFlow::Continue
        });
      } // Right click
      _ => (),
    });

    wid.add_controller(gesture);
    wid.set_cursor_from_name(Some("pointer"));
  }

  /// Make widget clickable
  pub fn link_button(btn: &impl WidgetExt, link: impl AsRef<str>, revealer: Option<gtk::Revealer>) {
    let controller = gtk::EventControllerLegacy::new();
    let link_c = link.as_ref().to_string();
    let revealer_c = revealer.clone();
    let btn_c = btn.clone();
    controller.connect_event(move |_, event| {
      // Only handle button-press events
      if event.event_type() == gtk::gdk::EventType::ButtonPress {
        // Downcast and inspect which mouse button
        let be: gtk::gdk::ButtonEvent = event.clone().downcast().unwrap();
        match be.button() {
          1 => {
            // Left-click: open URL in default browser
            if let Err(e) = gtk::gio::AppInfo::launch_default_for_uri(&link_c, None::<&gtk::gdk::AppLaunchContext>) {
              eprintln!("{}{}", ("Failed to open URL: "), e);
            }
          }
          3 => {
            // Right-click: copy URL to clipboard
            let display = btn_c.display();
            let clipboard = DisplayExt::clipboard(&display);
            clipboard.set_text(&link_c);
            // cb.borrow_mut().set_text(&link_c).unwrap();

            if let Some(rev) = &revealer_c {
              rev.set_reveal_child(true);
            }

            let revealer_c_c = revealer_c.clone();
            gtk::glib::timeout_add_seconds_local(2, move || {
              // hide again
              if let Some(rev) = &revealer_c_c {
                rev.set_reveal_child(false);
              }
              gtk::glib::ControlFlow::Continue
            });

            // Show "Link copied" desktop notification
            // let notificaion = gtk::gio::Notification::new(("Link copied"));
            // notificaion.set_body(Some(&format!("Copied {} to clipboard", link_c)));
          }
          _ => {}
        }
      }
      gtk::glib::Propagation::Proceed
    });

    // Attach the controller to our button
    btn.add_controller(controller);
  }

  // /// Make label clickable
  // pub fn make_lbl_clickable(label: &gtk::Label, revealer: Option<gtk::Revealer>) {
  //   let gesture = gtk::GestureClick::builder().button(0).build();

  //   let cb = std::rc::Rc::new(std::cell::RefCell::new(arboard::Clipboard::new().unwrap()));

  //   let lbl_c = label.clone();
  //   let revealer_c = revealer.clone();
  //   gesture.connect_pressed(move |g, _, _, _| match g.current_button() {
  //     3 => {
  //       cb.borrow_mut().set_text(&lbl_c.text().to_string()).unwrap();

  //       if let Some(rev) = &revealer_c {
  //         rev.set_reveal_child(true);
  //       }

  //       let revealer_c_c = revealer_c.clone();
  //       gtk::glib::timeout_add_seconds_local(2, move || {
  //         // hide again
  //         if let Some(rev) = &revealer_c_c {
  //           rev.set_reveal_child(false);
  //         }
  //         gtk::glib::ControlFlow::Continue
  //       });
  //     } // Right click
  //     _ => (),
  //   });

  //   label.add_controller(gesture);
  //   label.set_cursor_from_name(Some("pointer"));
  // }

  pub fn drag_n_drop(entry: &gtk::Entry) {
    let entry_c = entry.clone();

    // Create a DropTarget for files
    let drop_target = gtk::DropTarget::new(gtk::gdk::FileList::static_type(), gtk::gdk::DragAction::COPY);

    drop_target.connect_drop(move |_target, value, _, _| {
      if let Ok(file_list) = value.get::<gtk::gdk::FileList>() {
        if let Some(file) = file_list.files().first() {
          if let Some(path) = file.path() {
            entry_c.set_text(path.to_string_lossy().as_ref());
            return true;
          }
        }
      }
      false
    });

    // Attach drop target to the entry
    entry.add_controller(drop_target);
  }

  pub fn coloured_circle(size: i32, colour: std::rc::Rc<std::cell::RefCell<gtk::gdk::RGBA>>) -> gtk::DrawingArea {
    let drawing_area = gtk::DrawingArea::new();
    drawing_area.set_content_width(size);
    drawing_area.set_content_height(size);

    // 2. Set the function that will do the actual drawing
    drawing_area.set_draw_func(move |_area, cr, width, height| {
      let colour_b = colour.borrow_mut();
      // Define the color (red, fully opaque)
      // RGBA values are between 0.0 and 1.0
      cr.set_source_rgba(colour_b.red() as f64, colour_b.green() as f64, colour_b.blue() as f64, colour_b.alpha() as f64); // Red

      // Draw a circle in the center of the area
      let radius = f64::from(width.min(height)) / 2.0;
      cr.arc(
        f64::from(width) / 2.0,     // center x
        f64::from(height) / 2.0,    // center y
        radius,                     // radius
        0.0,                        // start angle
        2.0 * std::f64::consts::PI, // end angle (full circle)
      );

      // Fill the path with the current color
      cr.fill().expect("Cairo fill failed");
    });

    drawing_area
  }

  pub fn bytes_2_aspect(img_bytes: &[u8], width: i32) -> Option<AspectImage> {
    let (w, h) = Self::img_natural_size(img_bytes)?;
    if w <= 0 || h <= 0 {
      return None;
    }
    Some(AspectImage::new(gtk::glib::Bytes::from(img_bytes), width, h as f64 / w as f64))
  }
}

mod aspect_imp {
  use gtk4 as gtk;
  use gtk::glib;
  use gtk::prelude::*;
  use gtk::subclass::prelude::*;
  use std::cell::{Cell, RefCell};

  #[derive(Default)]
  pub struct AspectImage {
    pub source: RefCell<Option<glib::Bytes>>,
    pub width: Cell<i32>,
    pub ratio: Cell<f64>,
    pub cache: RefCell<Option<((i32, i32, i32), gtk::gdk::Texture)>>,
  }

  #[glib::object_subclass]
  impl ObjectSubclass for AspectImage {
    const NAME: &'static str = "KutilityAspectImage";
    type Type = super::AspectImage;
    type ParentType = gtk::Widget;
  }

  impl ObjectImpl for AspectImage {}

  impl WidgetImpl for AspectImage {
    fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
      let width = self.width.get();
      let height = (width as f64 * self.ratio.get()).round() as i32;
      match orientation {
        gtk::Orientation::Horizontal => (width, width, -1, -1),
        gtk::Orientation::Vertical => (height, height, -1, -1),
        _ => (0, 0, -1, -1),
      }
    }

    fn snapshot(&self, snapshot: &gtk::Snapshot) {
      let widget = self.obj();
      let (w, h) = (widget.width(), widget.height());
      if w <= 0 || h <= 0 {
        return;
      }

      let scale = widget.scale_factor().max(1);
      let Some(texture) = self.texture_for((w, h, scale), w, h) else {
        return;
      };

      snapshot.append_texture(&texture, &gtk::graphene::Rect::new(0.0, 0.0, w as f32, h as f32));
    }
  }

  impl AspectImage {
    fn texture_for(&self, key: (i32, i32, i32), w: i32, h: i32) -> Option<gtk::gdk::Texture> {
      if let Some((cached, texture)) = self.cache.borrow().as_ref() {
        if *cached == key {
          return Some(texture.clone());
        }
      }

      let source = self.source.borrow().clone()?;
      let scale = key.2;
      let texture = super::GTKutility::bytes_2_texture(source.as_ref(), w * scale, h * scale)?;
      self.cache.replace(Some((key, texture.clone())));
      Some(texture)
    }
  }
}

gtk::glib::wrapper! {
  pub struct AspectImage(ObjectSubclass<aspect_imp::AspectImage>) @extends gtk::Widget, @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl AspectImage {
  pub fn new(source: gtk::glib::Bytes, width: i32, ratio: f64) -> Self {
    let image: Self = gtk::glib::Object::builder().build();
    image.imp().source.replace(Some(source));
    image.imp().width.set(width.max(1));
    image.imp().ratio.set(ratio);
    image.set_halign(gtk::Align::Center);
    image
  }

  pub fn texture_size(&self) -> Option<(i32, i32)> {
    self.imp().cache.borrow().as_ref().map(|(_, texture)| (texture.width(), texture.height()))
  }
}


/// One event from a worker channel, as delivered to the GTK thread.
pub enum ChMsg<T> {
  Data(T),
  /// No message was waiting on this tick.
  Tick,
  /// Every sender is gone; returning `ControlFlow::Break` stops the source.
  Closed,
}

/// Poll a crossbeam channel on the GTK main thread and hand each message to
/// `handle`.
///
/// This is the one place a channel is turned into GTK work: the timer, the
/// drain loop and the disconnected handling are parameters, never rewritten at
/// a call site. `handle` is called once per queued message and then once with
/// [`ChMsg::Tick`], so a caller can do per-batch work without its own timer.
///
/// Never pass the same receiver to two `bridge_channel` calls: two pollers on
/// one channel steal each other's messages.
pub fn bridge_channel<T: Send + 'static>(rx: crossbeam::channel::Receiver<T>, interval: std::time::Duration, mut handle: impl FnMut(ChMsg<T>) -> gtk::glib::ControlFlow + 'static) -> gtk::glib::SourceId {
  gtk::glib::timeout_add_local(interval, move || {
    loop {
      match rx.try_recv() {
        Ok(msg) => {
          if let gtk::glib::ControlFlow::Break = handle(ChMsg::Data(msg)) {
            return gtk::glib::ControlFlow::Break;
          }
        }
        Err(crossbeam::channel::TryRecvError::Empty) => break,
        Err(crossbeam::channel::TryRecvError::Disconnected) => return handle(ChMsg::Closed),
      }
    }
    handle(ChMsg::Tick)
  })
}

/// Run `body` on one initialised GTK thread, for widget tests.
///
/// GTK may only be touched from the thread that called `gtk::init`, while test
/// harnesses run each test on its own thread. This funnels every body onto a
/// single initialised thread and serialises them, so tests neither race GTK
/// nor each need their own initialisation.
pub fn run_gtk(body: impl FnOnce() + Send + 'static) {
  use std::sync::{mpsc::Sender, Mutex, OnceLock};

  static GTK_SERIAL: Mutex<()> = Mutex::new(());
  static GTK_THREAD: OnceLock<Sender<Box<dyn FnOnce() + Send>>> = OnceLock::new();

  let _guard = GTK_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
  let tx = GTK_THREAD.get_or_init(|| {
    let (tx, rx) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();
    std::thread::Builder::new()
      .name("gtk-test".into())
      .spawn(move || {
        let _ = gtk::init();
        while let Ok(job) = rx.recv() {
          job();
        }
      })
      .ok();
    tx
  });

  let (done_tx, done_rx) = std::sync::mpsc::channel();
  tx.send(Box::new(move || {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
    let _ = done_tx.send(result);
  }))
  .ok();
  if let Ok(Err(panic)) = done_rx.recv() {
    std::panic::resume_unwind(panic);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn clearing_thread_state_drops_gtk_owners() {
    set_copy_notifier(|_| {});
    COPY_NOTIFIER.with(|slot| assert!(slot.borrow().is_some()));
    clear_thread_state();
    COPY_NOTIFIER.with(|slot| assert!(slot.borrow().is_none()));
    ACTIVE_TOAST.with(|slot| assert!(slot.borrow().is_none()));
  }
}
