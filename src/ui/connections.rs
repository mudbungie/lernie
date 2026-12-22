//! **The connections** — *Settings › Servers › connections* (DESIGN §4.52).
//!
//! Every channel this box holds, one block each, said in full: its name
//! here, its name on its host, the addresses it dials, where its files are,
//! what it last said, and which other connection dials the same address. The
//! roster folds two names for one server under one section; this page never
//! folds, because the question it answers is *what does this box hold*, and
//! two entries are two sets of files.
//!
//! **Removing is two clicks, and the way out is first** (§4.20's order).
//! The first click arms one entry and says what goes with it; the second
//! hands its name to the poster's lane (`crate::ui::model::forget`). The page
//! writes nothing itself and fires nothing on the wire.
//!
//! **The default server is listed and not removable.** It is the flat
//! root, not an entry, and the page says so rather than offering a control
//! that would unprovision the box.

use crate::channel::entries::{ENTRIES, WIRE};
use crate::ui::{Chunk, Held, Model, theme};

/// What the page says above the list.
pub const ABOUT: &str = "Every server this machine can reach. Each connection is four files kept \
     on this machine: a key, a certificate, the server's anchors and its address.";
/// The first click, before the entry's name.
pub const REMOVE: &str = "remove";
pub const REMOVE_HELP: &str =
    "asks before removing this connection; nothing is deleted until confirmed";
/// What the armed entry says before the second click.
pub const WARNING: &str = "Deletes this machine's key and certificate for this server. The server \
     still lists this machine until an operator there removes it, and joining again takes a new \
     offer.";
/// The way out, and the second click.
pub const KEEP: &str = "keep it";
pub const KEEP_HELP: &str = "leaves this connection as it is";
pub const CONFIRM: &str = "remove it";
pub const CONFIRM_HELP: &str = "deletes this connection's files from this machine";
/// What stands where the control would, on the default server.
pub const OWN: &str = "The server this machine was first set up with. It is not removed here.";
/// What a connection with no readable address says.
pub const NO_ADDRESS: &str = "no address: this machine holds none for it";

/// The first click's word for one entry — the name is in it, so two rows'
/// controls are two things.
pub fn remove(name: &str) -> String {
    format!("{REMOVE} {name}")
}

/// **What one connection is, a line per fact.**
pub fn facts(chunk: &Chunk, roster: &[Chunk]) -> Vec<String> {
    let channel = &chunk.channel;
    let mut said = Vec::new();
    if let Some(there) = &channel.named_there {
        said.push(format!("called {there:?} on that server"));
    }
    said.push(match &channel.dials {
        Some(at) => format!("address {at}"),
        None => NO_ADDRESS.to_owned(),
    });
    let twins: Vec<&str> = roster
        .iter()
        .map(|other| &other.channel)
        .filter(|other| other.name != channel.name && other.dials == channel.dials)
        .filter(|_| channel.dials.is_some())
        .map(|other| other.name.as_str())
        .collect();
    if !twins.is_empty() {
        said.push(format!(
            "same address as {} — two connections to one server",
            twins.join(", ")
        ));
    }
    said.push(match &channel.named_there {
        Some(_) => format!(
            "files: {WIRE}/{ENTRIES}/{} under this machine's data root",
            channel.name
        ),
        None => format!("files: {WIRE} under this machine's data root"),
    });
    said.push(match &chunk.held {
        Held::Unheard => crate::ui::roster::NOT_ANSWERED.to_owned(),
        Held::Heard => {
            let names: Vec<&str> = chunk
                .workspaces
                .iter()
                .map(|row| row.workspace.as_str())
                .collect();
            match names.as_slice() {
                [] => "connected, no workspaces yet".to_owned(),
                [one] => format!("connected, 1 workspace: {one}"),
                many => format!("connected, {} workspaces: {}", many.len(), many.join(", ")),
            }
        }
        held @ (Held::Unheld(_) | Held::Refused(_)) => held.said().unwrap_or_default(),
    });
    said
}

/// Paint the page and take what is clicked on it.
pub fn render(ui: &mut egui::Ui, model: &mut Model) {
    ui.add(egui::Label::new(egui::RichText::new(ABOUT).color(theme::INK_WEAK)).wrap());
    if let Some(why) = &model.servers.forgetting.refused {
        ui.add(egui::Label::new(egui::RichText::new(why).color(theme::NOTICE)).wrap());
    }
    let roster = model.roster.clone();
    ui.add_space(theme::space::S);
    theme::paint::hairline(ui);
    ui.add_space(theme::space::S);
    for chunk in &roster {
        let name = &chunk.channel.name;
        let entry = chunk.channel.named_there.is_some();
        let armed = model.servers.forgetting.armed.as_deref() == Some(name);
        let said = facts(chunk, &roster).join("\n");
        let (mut arm, mut keep, mut forget) = (false, false, false);
        theme::paint::laid(
            ui,
            &mut |ui| {
                theme::paint::title(ui, name);
                theme::paint::detail(ui, &said, theme::INK_WEAK);
                if !entry {
                    theme::paint::detail(ui, OWN, theme::INK_FAINT);
                }
                if armed {
                    theme::paint::detail(ui, WARNING, theme::NOTICE);
                }
            },
            &mut |ui| {
                if armed {
                    forget |= theme::paint::button(ui, CONFIRM, true, CONFIRM_HELP).clicked();
                    keep |= theme::paint::button(ui, KEEP, true, KEEP_HELP).clicked();
                } else if entry {
                    arm |= theme::paint::button(ui, &remove(name), true, REMOVE_HELP).clicked();
                }
            },
        );
        if arm {
            model.arm_forget(name);
        }
        if keep {
            model.disarm_forget();
        }
        if forget {
            model.forget();
        }
    }
}

#[cfg(test)]
mod tests;
