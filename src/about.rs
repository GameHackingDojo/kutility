use gtk::prelude::*;
use gtk4 as gtk;
use std::sync::Once;

const CSS: &str = "
.kt-about-desc {
  color: var(--fg-secondary);
}
.kt-about-version {
  background-color: var(--bg-secondary);
  color: var(--accent);
  border-radius: 999px;
  padding: 4px 20px;
  font-size: 1.05em;
  font-weight: 600;
}
.kt-about-links {
  background-color: var(--bg-secondary);
  border: 1px solid var(--border);
  border-radius: 12px;
}
.kt-about-link {
  border-radius: 0;
  padding: 0;
}
.kt-about-link:hover {
  background-color: var(--bg-main);
}
.kt-about-link-icon {
  color: var(--accent);
}
.kt-about-footer {
  color: var(--fg-secondary);
}
";

pub struct AboutLink {
  pub icon: String,
  pub label: String,
  pub url: String,
}

pub struct AboutInfo<'a> {
  pub app_name: String,
  pub version: String,
  pub description: String,
  pub app_icon: Option<&'a [u8]>,
  pub app_icon_size: i32,
  pub footer_icon: Option<&'a [u8]>,
  pub footer_icon_width: i32,
  pub links: Vec<AboutLink>,
  pub copyright: String,
  pub license: String,
}

impl<'a> AboutInfo<'a> {
  pub fn new(app_name: impl Into<String>, version: impl Into<String>) -> Self {
    let app_name = app_name.into();
    let version = version.into();
    Self { app_name, version, description: String::new(), app_icon: None, app_icon_size: 128, footer_icon: None, footer_icon_width: 64, links: Vec::new(), copyright: String::new(), license: String::new() }
  }

  pub fn description(mut self, description: impl Into<String>) -> Self {
    self.description = description.into();
    self
  }

  pub fn app_icon(mut self, icon: &'a [u8]) -> Self {
    self.app_icon = Some(icon);
    self
  }

  pub fn app_icon_size(mut self, size: i32) -> Self {
    self.app_icon_size = size;
    self
  }

  pub fn footer_icon(mut self, icon: &'a [u8]) -> Self {
    self.footer_icon = Some(icon);
    self
  }

  pub fn footer_icon_width(mut self, width: i32) -> Self {
    self.footer_icon_width = width;
    self
  }

  pub fn link(mut self, icon: impl Into<String>, label: impl Into<String>, url: impl Into<String>) -> Self {
    self.links.push(AboutLink { icon: icon.into(), label: label.into(), url: url.into() });
    self
  }

  pub fn copyright(mut self, copyright: impl Into<String>) -> Self {
    self.copyright = copyright.into();
    self
  }

  pub fn license(mut self, license: impl Into<String>) -> Self {
    self.license = license.into();
    self
  }
}

fn install_css() {
  static ONCE: Once = Once::new();
  ONCE.call_once(|| {
    let Some(display) = gtk::gdk::Display::default() else {
      return;
    };
    let provider = gtk::CssProvider::new();
    provider.load_from_string(CSS);
    gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
  });
}

fn open_url(url: &str) {
  let _ = gtk::gio::AppInfo::launch_default_for_uri(url, None::<&gtk::gio::AppLaunchContext>);
}

fn link_row(icon: &str, label: &str, url: &str) -> gtk::Button {
  let content = gtk::Box::new(gtk::Orientation::Horizontal, 12);
  content.set_hexpand(true);
  content.set_margin_top(10);
  content.set_margin_bottom(10);
  content.set_margin_start(14);
  content.set_margin_end(14);

  let image = gtk::Image::from_icon_name(icon);
  image.set_pixel_size(18);
  image.add_css_class("kt-about-link-icon");
  content.append(&image);

  let text = gtk::Label::new(Some(label));
  text.set_xalign(0.0);
  text.set_hexpand(true);
  content.append(&text);

  let arrow = gtk::Image::from_icon_name("go-next-symbolic");
  arrow.set_pixel_size(16);
  arrow.add_css_class("dim-label");
  content.append(&arrow);

  let button = gtk::Button::builder().child(&content).tooltip_text(url).hexpand(true).build();
  button.add_css_class("flat");
  button.add_css_class("kt-about-link");
  let url = url.to_owned();
  button.connect_clicked(move |_| open_url(&url));
  button
}

fn link_card(links: &[AboutLink]) -> Option<gtk::Box> {
  let rows: Vec<&AboutLink> = links.iter().filter(|link| !link.url.is_empty()).collect();
  if rows.is_empty() {
    return None;
  }

  let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
  card.add_css_class("kt-about-links");
  card.set_overflow(gtk::Overflow::Hidden);

  for (index, link) in rows.iter().enumerate() {
    if index > 0 {
      card.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    }
    card.append(&link_row(&link.icon, &link.label, &link.url));
  }

  Some(card)
}

pub fn about_window(parent: &gtk::ApplicationWindow, info: &AboutInfo) -> gtk::Window {
  install_css();

  let win = gtk::Window::builder().transient_for(parent).modal(true).destroy_with_parent(true).resizable(false).default_width(400).title("About").build();

  let header = gtk::HeaderBar::builder().show_title_buttons(true).build();
  win.set_titlebar(Some(&header));

  let root = gtk::Box::new(gtk::Orientation::Vertical, 12);
  root.set_margin_top(24);
  root.set_margin_bottom(24);
  root.set_margin_start(24);
  root.set_margin_end(24);
  win.set_child(Some(&root));

  if let Some(icon) = info.app_icon.and_then(|bytes| crate::gtk::GTKutility::bytes_2_aspect(bytes, info.app_icon_size)) {
    root.append(&icon);
  }

  let name = gtk::Label::new(Some(&info.app_name));
  name.add_css_class("title-1");
  name.set_halign(gtk::Align::Center);
  root.append(&name);

  if !info.version.is_empty() {
    let version = gtk::Label::new(Some(&info.version));
    version.add_css_class("kt-about-version");
    version.set_halign(gtk::Align::Center);
    root.append(&version);
  }

  if !info.description.is_empty() {
    let desc = gtk::Label::new(Some(&info.description));
    desc.add_css_class("kt-about-desc");
    desc.set_wrap(true);
    desc.set_justify(gtk::Justification::Center);
    desc.set_max_width_chars(42);
    desc.set_halign(gtk::Align::Center);
    root.append(&desc);
  }

  if let Some(card) = link_card(&info.links) {
    root.append(&card);
  }

  if let Some(icon) = info.footer_icon.and_then(|bytes| crate::gtk::GTKutility::bytes_2_aspect(bytes, info.footer_icon_width)) {
    icon.set_margin_top(4);
    root.append(&icon);
  }

  if !info.copyright.is_empty() {
    let copyright = gtk::Label::new(Some(&info.copyright));
    copyright.add_css_class("kt-about-footer");
    copyright.set_wrap(true);
    copyright.set_justify(gtk::Justification::Center);
    copyright.set_halign(gtk::Align::Center);
    copyright.set_margin_top(4);
    root.append(&copyright);
  }

  if !info.license.is_empty() {
    let license = gtk::Label::new(Some(&info.license));
    license.add_css_class("kt-about-footer");
    license.set_halign(gtk::Align::Center);
    root.append(&license);
  }

  win.present();
  win
}
