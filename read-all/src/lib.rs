use std::cell::{
   Cell,
   RefCell,
};

use exports::sunbird::plugin::ui_handler;
use sunbird::plugin::{
   host::sleep,
   json::Value,
   discord_write::{
      Write,
      WriteMethod,
      mark_read,
      send,
   },
   log::{
      Level,
      write,
   },
   stores::{
      self,
      sql,
   },
   ui::{
      Button,
      ButtonStyle,
      Component,
      Mounted,
      Node,
      mount,
      toast,
   },
};
use sunbird_sdk::Slot;

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "includeMuted",
      title = "Include muted servers",
      description = "When off, muted servers are skipped",
      default = true
   )]
   include_muted:         bool,
   #[setting(
      key = "blacklistedGuildIds",
      title = "Blacklisted server IDs",
      description = "Comma-separated server IDs to skip",
      default = ""
   )]
   blacklisted_guild_ids: String,
}

thread_local! {
   static BUTTON: RefCell<Option<Mounted>> = const { RefCell::new(None) };
   static BUSY: Cell<bool> = const { Cell::new(false) };
}

fn look() -> Component {
   Component::Button(Button {
      label:    "Read All".to_owned(),
      icon:     None,
      style:    ButtonStyle::Secondary,
      active:   false,
      disabled: false,
   })
}

fn plural(count: usize, word: &str) -> String {
   let ending = if count == 1 { "" } else { "s" };
   format!("{count} {word}{ending}")
}

/// Each server channel with messages past its read state, or, with no read
/// state yet, past the day the user joined the server, or with a mention in
/// it: the server, the channel and its last message. Channels never opened
/// have no read state, so joining on one alone would miss their servers. The
/// last message is the newer of the channel's and the read state's, since the
/// cached channel can lag behind and acking it would leave newer ones unread.
const UNREAD: &str = "SELECT CAST(substr(c.k, 1, 20) AS INTEGER) AS g, CAST(substr(c.k, -20) AS INTEGER) AS ch, max(coalesce(CAST(json_extract(CAST(c.v AS TEXT), '$.last_message_id') AS INTEGER), 0), coalesce(CAST(json_extract(CAST(r.v AS TEXT), '$.last_message_id') AS INTEGER), 0)) AS m FROM channels c LEFT JOIN read_states r ON r.k = substr(c.k, -20) LEFT JOIN guilds g ON g.k = substr(c.k, 1, 20) WHERE substr(c.k, 1, 20) <> '00000000000000000000' AND json_extract(CAST(c.v AS TEXT), '$.type') IN (0, 2, 5, 10, 11, 12, 13, 15, 16) AND m > 0 AND (m > coalesce(CAST(json_extract(CAST(r.v AS TEXT), '$.ack_message_id') AS INTEGER), (CAST(json_extract(CAST(g.v AS TEXT), '$.joined_at_ms') AS INTEGER) - 1420070400000) << 22, m) OR coalesce(json_extract(CAST(r.v AS TEXT), '$.mention_count'), 0) > 0)";

/// How many DMs have messages past their read state.
const UNREAD_DMS: &str = "SELECT count(*) FROM channels c JOIN read_states r ON r.k = substr(c.k, \
                          -20) WHERE substr(c.k, 1, 20) = '00000000000000000000' AND \
                          CAST(json_extract(CAST(c.v AS TEXT), '$.last_message_id') AS INTEGER) > \
                          CAST(json_extract(CAST(r.v AS TEXT), '$.ack_message_id') AS INTEGER)";

/// Discord takes at most this many read states in one bulk ack.
const BATCH: usize = 100;

/// Servers muted until a time still to come, or for good.
const MUTED: &str = "SELECT k FROM user_guild_settings WHERE json_extract(CAST(v AS TEXT), \
                     '$.muted') = 1 AND coalesce(json_extract(CAST(v AS TEXT), \
                     '$.mute_config.end_time'), '9') > strftime('%Y-%m-%dT%H:%M:%S', 'now')";

fn id(cell: &stores::Cell) -> Option<u64> {
   match cell {
      stores::Cell::Text(text) => text.parse().ok(),
      stores::Cell::Integer(id) => u64::try_from(*id).ok(),
      _ => None,
   }
}

async fn ids(query: &str) -> Result<Vec<Option<u64>>, String> {
   let rows = sql(query.to_owned(), Vec::new()).await?;
   Ok(rows
      .rows
      .iter()
      .map(|row| row.first().and_then(id))
      .collect())
}

struct Unread {
   guild:   u64,
   channel: u64,
   message: u64,
}

async fn unread_channels() -> Result<Vec<Unread>, String> {
   let rows = sql(UNREAD.to_owned(), Vec::new()).await?;
   Ok(rows
      .rows
      .iter()
      .filter_map(|row| {
         Some(Unread {
            guild:   id(row.first()?)?,
            channel: id(row.get(1)?)?,
            message: id(row.get(2)?)?,
         })
      })
      .collect())
}

async fn unread_dms() -> usize {
   match sql(UNREAD_DMS.to_owned(), Vec::new()).await {
      Ok(rows) => {
         rows.rows
            .first()
            .and_then(|row| row.first())
            .and_then(id)
            .and_then(|count| usize::try_from(count).ok())
            .unwrap_or(0)
      },
      Err(_) => 0,
   }
}

/// Pause between bulk acks, so a burst of them stays under the rate limit.
const GAP_MS: u32 = 300;

/// How often one batch is retried after Discord asks to slow down.
const RETRIES: u32 = 5;

/// What the bulk acks left undone.
#[derive(Default)]
struct Outcome {
   /// Channels Discord refused one by one, so they stay unread.
   refused: usize,
   /// The last refusal, like `400: Invalid Form Body`.
   reason:  Option<String>,
}

fn body(batch: &[&Unread]) -> String {
   let states = batch
      .iter()
      .map(|unread| {
         format!(
            "{{\"channel_id\":\"{}\",\"message_id\":\"{}\",\"read_state_type\":0}}",
            unread.channel, unread.message
         )
      })
      .collect::<Vec<_>>()
      .join(",");
   format!("{{\"read_states\":[{states}]}}")
}

/// Sends one bulk ack, waiting out rate limits. `Ok` when Discord took it,
/// else the status and Discord's message.
async fn send_batch(batch: &[&Unread]) -> Result<(), (u16, String)> {
   let mut tries = 0;
   loop {
      let request = Write {
         method: WriteMethod::Post,
         path:   "/read-states/ack-bulk".to_owned(),
         body:   Some(body(batch)),
      };
      let response = send(request).await.map_err(|err| (0, format!("{err:?}")))?;
      if (200..300).contains(&response.status) {
         return Ok(());
      }
      let parsed = Value::parse(&response.body);
      if response.status == 429 && tries < RETRIES {
         tries += 1;
         let wait = parsed
            .as_ref()
            .and_then(|body| body.get("retry_after")?.number())
            .unwrap_or(1.0);
         #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
         sleep((wait * 1000.0).clamp(250.0, 60_000.0) as u32 + 100).await;
         continue;
      }
      let message = parsed
         .and_then(|body| body.get("message")?.text())
         .unwrap_or_else(|| response.body.chars().take(120).collect());
      return Err((response.status, message));
   }
}

/// Acks `channels` the way Vencord's button does, with `/read-states/ack-bulk`,
/// so every channel is marked rather than only what the server menu's Mark
/// As Read reaches. A batch Discord refuses is split in half until the
/// channels it refuses are found and left out, so one channel the user can't
/// see doesn't keep a hundred others unread.
async fn ack(channels: &[&Unread]) -> Outcome {
   let mut outcome = Outcome::default();
   let mut queue = channels.chunks(BATCH).collect::<Vec<_>>();
   queue.reverse();
   let mut first = true;
   while let Some(batch) = queue.pop() {
      if !first {
         sleep(GAP_MS).await;
      }
      first = false;
      match send_batch(batch).await {
         Ok(()) => {},
         Err((status, message)) => {
            write(
               Level::Warn,
               &format!(
                  "read-all: ack-bulk of {} answered {status}: {message}",
                  batch.len()
               ),
            );
            let splittable = matches!(status, 400 | 403 | 404) && batch.len() > 1;
            if splittable {
               let (left, right) = batch.split_at(batch.len() / 2);
               queue.push(right);
               queue.push(left);
            } else {
               outcome.refused += batch.len();
               outcome.reason = Some(format!("{status}: {message}"));
            }
         },
      }
   }
   outcome
}

async fn read_all() -> Result<(), String> {
   let unread = unread_channels().await?;
   let dms = unread_dms().await;
   let mut servers = unread.iter().map(|unread| unread.guild).collect::<Vec<u64>>();
   servers.sort_unstable();
   servers.dedup();

   let options = Options::load();
   let blacklist = options
      .blacklisted_guild_ids
      .split(',')
      .filter_map(|id| id.trim().parse::<u64>().ok())
      .collect::<Vec<_>>();
   let muted_servers = if options.include_muted {
      Vec::new()
   } else {
      ids(MUTED).await?.into_iter().flatten().collect()
   };
   let blacklisted = servers.iter().filter(|id| blacklist.contains(id)).count();
   let eligible = servers
      .iter()
      .copied()
      .filter(|id| !blacklist.contains(id) && !muted_servers.contains(id))
      .collect::<Vec<_>>();
   let muted = servers.len() - blacklisted - eligible.len();

   let skipped = [(blacklisted, "blacklisted"), (muted, "muted")]
      .into_iter()
      .filter(|&(count, _)| count > 0)
      .map(|(count, why)| format!("{count} {why}"))
      .collect::<Vec<_>>()
      .join(", ");

   if eligible.is_empty() {
      if !skipped.is_empty() {
         toast(&format!("No servers marked as read ({skipped})"));
      } else if dms > 0 {
         toast(&format!(
            "No unread servers ({} left untouched)",
            plural(dms, "unread DM")
         ));
      } else {
         toast("No unread servers");
      }
      return Ok(());
   }

   let channels = unread
      .iter()
      .filter(|unread| eligible.contains(&unread.guild))
      .collect::<Vec<_>>();
   toast(&format!(
      "Marking {} in {}…",
      plural(channels.len(), "channel"),
      plural(eligible.len(), "server")
   ));
   let outcome = ack(&channels).await;
   let count = eligible.len();
   let suffix = if skipped.is_empty() {
      String::new()
   } else {
      format!(" ({skipped} skipped)")
   };
   match &outcome.reason {
      None => {
         toast(&format!(
            "Marked {} as read{suffix}",
            plural(count, "server")
         ));
      },
      Some(reason) => {
         toast(&format!(
            "Marked {} as read, {} refused ({reason}){suffix}",
            plural(count, "server"),
            plural(outcome.refused, "channel")
         ));
      },
   }
   // Discord's own Mark As Read as well, so the server list updates at once
   // where it reaches. The bulk ack above already did the marking, so its
   // errors (such as no request left to send) don't matter.
   if let Err(err) = mark_read(eligible).await {
      write(Level::Info, &format!("read-all: Mark As Read: {err}"));
   }
   Ok(())
}

struct ReadAll;

#[sunbird_sdk::plugin(
   platform: "desktop",
   grants: [discord_write, gateway],
   settings: Options,
   description: "Adds a button under Home in the server list that marks every server as read (Desktop)",
   version: "1.3.2",
   author: "acasamit, toxin.zero, MarcelBaka",
)]
impl Plugin for ReadAll {
   async fn init() -> Result<(), String> {
      let node = Node::create(0, &look())?;
      match mount(Slot::ServerList.name(), &node) {
         Ok(mounted) => BUTTON.set(Some(mounted)),
         Err(err) => {
            write(
               Level::Info,
               &format!("read-all: no server list button: {}", err.name()),
            )
         },
      }
      Ok(())
   }

   async fn ui_event(_tag: u32, event: ui_handler::Event, _place: sunbird::plugin::types::Place) {
      if !matches!(event, ui_handler::Event::Press) || BUSY.replace(true) {
         return;
      }
      if let Err(err) = read_all().await {
         write(Level::Warn, &format!("read-all: {err}"));
         toast("Couldn't mark servers as read");
      }
      BUSY.set(false);
   }
}
