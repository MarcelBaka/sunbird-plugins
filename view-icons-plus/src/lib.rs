// Like Vencord's ViewIcons: "View Avatar" and "View Banner" on a person's
// context menu, "View Icon" and "View Banner" on a server's, each opening the
// picture at full size in a page with buttons to open it in the browser or
// copy its link.

use std::cell::RefCell;

use exports::sunbird::plugin::ui_handler::Event;
use sunbird::plugin::{
   discord::get as discord_get,
   json::Value,
   log::{
      Level,
      write,
   },
   types::Place,
   ui::{
      Action,
      Align,
      Button,
      ButtonStyle,
      Choice,
      Component,
      Image,
      MenuTarget,
      MessageAction,
      Mounted,
      Node,
      Space,
      Stack,
      add_menu_action,
      copy,
      open_page,
      open_url,
      toast,
   },
};

const CDN: &str = "https://cdn.discordapp.com";

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Tag)]
enum Hook {
   UserAvatar,
   UserBanner,
   GuildIcon,
   GuildBanner,
   Page,
   OpenInBrowser,
   CopyLink,
}

#[derive(Clone, Copy, sunbird_sdk::Choice)]
enum Format {
   #[choice(value = "png", label = "PNG")]
   Png,
   #[choice(value = "webp", label = "WebP")]
   Webp,
   #[choice(value = "jpg", label = "JPG")]
   Jpg,
}

#[derive(Clone, Copy, sunbird_sdk::Choice)]
enum Size {
   #[choice(value = "256", label = "256")]
   S256,
   #[choice(value = "512", label = "512")]
   S512,
   #[choice(value = "1024", label = "1024")]
   S1024,
   #[choice(value = "2048", label = "2048")]
   S2048,
   #[choice(value = "4096", label = "4096")]
   S4096,
}

impl Size {
   fn px(self) -> u32 {
      match self {
         Self::S256 => 256,
         Self::S512 => 512,
         Self::S1024 => 1024,
         Self::S2048 => 2048,
         Self::S4096 => 4096,
      }
   }
}

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "format",
      title = "Image format",
      description = "Format for still images. Animated ones always open as GIF",
      default = Format::Png
   )]
   format: Format,
   #[setting(
      key = "size",
      title = "Image size",
      description = "Size of the image to open",
      default = Size::S1024
   )]
   size:   Size,
}

struct Page {
   _mounted: Mounted,
   url:      String,
}

thread_local! {
   static ACTIONS: RefCell<Vec<Action>> = const { RefCell::new(Vec::new()) };
   static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
}

/// What a picture is, for its CDN path and how big the page draws it.
#[derive(Clone, Copy)]
enum Kind {
   Avatar,
   Icon,
   Banner,
}

fn cdn_url(folder: &str, id: u64, hash: &str) -> String {
   let options = Options::load();
   let ext = if hash.starts_with("a_") {
      "gif"
   } else {
      match options.format {
         Format::Png => "png",
         Format::Webp => "webp",
         Format::Jpg => "jpg",
      }
   };
   let size = options.size.px();
   format!("{CDN}/{folder}/{id}/{hash}.{ext}?size={size}")
}

async fn fetch(path: &str) -> Result<Value, String> {
   let response = discord_get(path.to_owned())
      .await
      .map_err(|err| format!("{err:?}"))?;
   if !(200..300).contains(&response.status) {
      return Err(format!("Discord answered {} for {path}", response.status));
   }
   Value::parse(&response.body).ok_or_else(|| format!("{path} is not JSON"))
}

fn text(value: &Value, key: &str) -> Option<String> {
   value
      .get(key)
      .and_then(|field| field.text())
      .filter(|text| !text.is_empty())
}

fn display_name(user: &Value) -> String {
   text(user, "global_name")
      .or_else(|| text(user, "username"))
      .unwrap_or_else(|| "User".to_owned())
}

/// The picture for `hook` on person or server `id`, with a page title, or
/// `None` when there is none.
async fn resolve(hook: Hook, id: u64) -> Result<Option<(String, String, Kind)>, String> {
   match hook {
      Hook::UserAvatar => {
         let user = fetch(&format!("/users/{id}")).await?;
         let name = display_name(&user);
         let url = match text(&user, "avatar") {
            Some(hash) => cdn_url("avatars", id, &hash),
            // Discord's default avatars, picked the way the client does for
            // new usernames.
            None => format!("{CDN}/embed/avatars/{}.png", (id >> 22) % 6),
         };
         Ok(Some((format!("{name} · Avatar"), url, Kind::Avatar)))
      },
      Hook::UserBanner => {
         let user = fetch(&format!("/users/{id}")).await?;
         let name = display_name(&user);
         let mut hash = text(&user, "banner");
         if hash.is_none() {
            // `/users/{id}` leaves the banner out for some people; the
            // profile carries it.
            if let Ok(profile) = fetch(&format!("/users/{id}/profile")).await {
               hash = profile
                  .get("user")
                  .and_then(|user| text(&user, "banner"))
                  .or_else(|| profile.get("user_profile").and_then(|p| text(&p, "banner")));
            }
         }
         Ok(hash.map(|hash| {
            (
               format!("{name} · Banner"),
               cdn_url("banners", id, &hash),
               Kind::Banner,
            )
         }))
      },
      Hook::GuildIcon | Hook::GuildBanner => {
         let guild = fetch(&format!("/guilds/{id}")).await?;
         let name = text(&guild, "name").unwrap_or_else(|| "Server".to_owned());
         let (key, folder, label, kind) = if hook == Hook::GuildIcon {
            ("icon", "icons", "Icon", Kind::Icon)
         } else {
            ("banner", "banners", "Banner", Kind::Banner)
         };
         Ok(text(&guild, key).map(|hash| {
            (
               format!("{name} · {label}"),
               cdn_url(folder, id, &hash),
               kind,
            )
         }))
      },
      Hook::Page | Hook::OpenInBrowser | Hook::CopyLink => Ok(None),
   }
}

fn node(tag: Hook, component: &Component) -> Result<Node, String> {
   Node::create(u32::from(tag), component).map_err(|err| err.name().to_owned())
}

fn button(label: &str, tag: Hook) -> Result<Node, String> {
   node(
      tag,
      &Component::Button(Button {
         label:    label.to_owned(),
         icon:     None,
         style:    ButtonStyle::Secondary,
         active:   false,
         disabled: false,
      }),
   )
}

fn show(title: &str, url: String, kind: Kind) -> Result<(), String> {
   let (width, height) = match kind {
      Kind::Avatar | Kind::Icon => (384, 384),
      Kind::Banner => (600, 240),
   };
   let root = node(
      Hook::Page,
      &Component::Column(Stack {
         gap:   Space::Md,
         align: Align::Center,
         wrap:  false,
      }),
   )?;
   root.insert(
      &Node::create(
         0,
         &Component::Image(Image {
            url: url.clone(),
            width,
            height,
         }),
      )
      .map_err(|err| err.name().to_owned())?,
      None,
   );
   let row = Node::create(
      0,
      &Component::Row(Stack {
         gap:   Space::Sm,
         align: Align::Center,
         wrap:  true,
      }),
   )
   .map_err(|err| err.name().to_owned())?;
   row.insert(&button("Open in browser", Hook::OpenInBrowser)?, None);
   row.insert(&button("Copy link", Hook::CopyLink)?, None);
   root.insert(&row, None);

   let mounted = open_page(title, &root).map_err(|err| err.name().to_owned())?;
   PAGE.set(Some(Page {
      _mounted: mounted,
      url,
   }));
   Ok(())
}

fn row(label: &str) -> MessageAction {
   MessageAction {
      row:         Choice {
         label:  label.to_owned(),
         icon:   None,
         danger: false,
      },
      priority:    0,
      conditional: false,
      children:    vec![],
   }
}

struct ViewIconsPlus;

#[sunbird_sdk::plugin(
   platform: "desktop",
   grants: [discord_read],
   tags: Hook,
   settings: Options,
   description: "Adds View Avatar, View Banner and View Icon to the context menus of people and servers (Desktop)",
   version: "1.0.1",
   author: "MarcelBaka",
)]
impl Plugin for ViewIconsPlus {
   async fn init() -> Result<(), String> {
      let rows = [
         (Hook::UserAvatar, MenuTarget::User, "View Avatar"),
         (Hook::UserBanner, MenuTarget::User, "View Banner"),
         (Hook::GuildIcon, MenuTarget::Guild, "View Icon"),
         (Hook::GuildBanner, MenuTarget::Guild, "View Banner"),
      ];
      for (hook, target, label) in rows {
         match add_menu_action(u32::from(hook), target, &row(label)) {
            Ok(action) => ACTIONS.with_borrow_mut(|actions| actions.push(action)),
            Err(err) => {
               write(
                  Level::Warn,
                  &format!("view-icons-plus: no \"{label}\" row: {}", err.name()),
               )
            },
         }
      }
      Ok(())
   }

   async fn menu_action(tag: Hook, _child: Option<u32>, _target: MenuTarget, id: u64) {
      match resolve(tag, id).await {
         Ok(Some((title, url, kind))) => {
            if let Err(err) = show(&title, url, kind) {
               write(Level::Warn, &format!("view-icons-plus: page failed: {err}"));
               toast("Couldn't open the image");
            }
         },
         Ok(None) => {
            toast(match tag {
               Hook::UserBanner | Hook::GuildBanner => "No banner set",
               _ => "No icon set",
            });
         },
         Err(err) => {
            write(Level::Warn, &format!("view-icons-plus: {err}"));
            toast("Couldn't load the image");
         },
      }
   }

   async fn ui_event(tag: Hook, event: Event, _place: Place) {
      if matches!(event, Event::Dismissed) && tag == Hook::Page {
         PAGE.set(None);
         return;
      }
      if !matches!(event, Event::Press) {
         return;
      }
      let url = PAGE.with_borrow(|page| page.as_ref().map(|page| page.url.clone()));
      let Some(url) = url else {
         return;
      };
      match tag {
         Hook::OpenInBrowser => {
            if open_url(&url).is_err() {
               toast("Couldn't open the browser");
            }
         },
         Hook::CopyLink => {
            copy(&url);
            toast("Copied link");
         },
         _ => {},
      }
   }
}
