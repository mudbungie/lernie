//! **What the world is charged**: each server's price table, its ceiling, the
//! spend against it, and the two acts that write them (REMOTE §9.23; DESIGN
//! §4.41; bl-9111).
//!
//! # A window-level pane, sectioned per channel
//!
//! `prices` names no workspace, so its control hangs off the roster beside
//! the trail's and the verb table's, and the pane is one section per channel
//! under the roster's own header — two servers are two tables, and a union
//! would say they were one. What the model holds and why the acts go down one
//! channel is `crate::ui::model::pricing`'s.
//!
//! # Nothing here is armed, and §4.20 is why
//!
//! A ceiling set under the world's spend has every conversation's tool calls
//! refused in band — conversations no control here names, which is §4.20's
//! amended test for an arming. It is not armed because the test's other half
//! fails: the act is undone by doing the other thing, ONCE. Raising the bound
//! or lifting it lets the next call through, and nothing was killed in
//! between. The cascade stop is armed because its undoing is a nudge per
//! conversation; this one's undoing is the control beside it, and the spend
//! line above both says what the bound is about to be measured against.

use crate::ui::{Model, PriceTable, theme};

/// **The word typed after the slash** that opens it (`crate::ui::slash`).
pub const WORD: &str = "prices";
/// What the page is about: the tree row's help, the menu's sentence, and
/// what the settings' search reads.
pub const ABOUT: &str = "what each model costs, and the ceiling on what a conversation may spend";
/// **The rows the settings' search finds on this page.**
pub const ROWS: [(&str, &str); 3] = [(CEILING, SET_HELP), (WHO, WHO_HELP), (RATES, RATES_HELP)];
/// What it says before any channel has answered.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// The heads, and the rows under them.
pub const NEW: &str = "price a model";
pub const WHO: &str = "provider and model";
pub const WHO_HELP: &str = "which model the price is for; * prices every model of that provider";
pub const RATES: &str = "rates";
pub const RATES_HELP: &str =
    "US dollars per million tokens: input, output, then cache read and cache write if they differ";
pub const CEILING: &str = "spend ceiling";
pub const PRICED: &str = "priced models";
/// What the four boxes ask for.
pub const PROVIDER_HINT: &str = "provider";
pub const MODEL_HINT: &str = "model, or *";
pub const RATES_HINT: &str = "3 15 0.3 3.75";
pub const BOUND_HINT: &str = "dollars";
/// How wide a box on a row stands.
const BOX: f32 = 160.0;
/// What a section with no row says — every count it reports is unpriced.
pub const NO_ROWS: &str = "no model has a price yet, so nothing shows a cost — price one above";
/// The act that writes the drafted row down one channel.
pub const PRICE: &str = "save price";
/// The act that deletes one row.
pub const UNPRICE: &str = "remove";
/// The act that sets the drafted bound.
pub const SET: &str = "set ceiling";
/// The act that lifts a standing bound.
pub const LIFT: &str = "remove ceiling";
/// What the four acts do.
pub const PRICE_HELP: &str = "records what this model costs, so its conversations show a spend";
pub const UNPRICE_HELP: &str = "forgets this model's price; its spend shows as unknown again";
pub const SET_HELP: &str =
    "caps what a conversation may spend; the server stops one that reaches it";
pub const LIFT_HELP: &str = "removes the ceiling";

/// Paint the pane and take the clicks on it. Answers whether there was one to
/// paint, so the shell knows whether the conversation still stands.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if !model.pricing() {
        return false;
    }
    let tables = model.pricing.tables.clone();
    if tables.is_empty() {
        theme::paint::empty(ui, NOT_ANSWERED);
        return true;
    }
    let many = model.roster.len() > 1;
    for table in &tables {
        if many {
            theme::paint::section(ui, &crate::ui::roster::header(&table.channel));
        }
        section(ui, model, table);
    }
    true
}

/// One box on a row.
fn boxed(ui: &mut egui::Ui, text: &mut String, hint: &str) {
    ui.add(
        egui::TextEdit::singleline(text)
            .desired_width(BOX)
            .hint_text(hint),
    );
}

/// **One server's prices**: the ceiling's row, the two rows that price a
/// model with the act beside the rates it sends, then every priced model
/// with its own removal at the right end.
///
/// **A reason a control stands down is the row's own sentence**, in weak ink
/// where the help would be — not a warning under the buttons, which read as
/// an error before anything had been typed (bl-fba7).
fn section(ui: &mut egui::Ui, model: &mut Model, table: &PriceTable) {
    use theme::paint::{button, item, laid, title};
    let channel = &table.channel;
    let unpriceable = model.unpriceable(channel);
    let unbounded = model.unbounded();
    let (mut price, mut set, mut lift) = (false, false, false);
    let standing = table.prices.standing();
    let ceiling = table.prices.ceiling.is_some();
    let draft = &mut model.pricing;
    item(
        ui,
        CEILING,
        &format!("{standing}\n{}", unbounded.as_deref().unwrap_or(SET_HELP)),
        &mut |ui| {
            if ceiling {
                let act = button(ui, LIFT, true, LIFT_HELP);
                crate::ui::act::tag(&act, &[crate::verbs::CEILING]);
                lift |= act.clicked();
            }
            let act = button(ui, SET, unbounded.is_none(), SET_HELP);
            crate::ui::act::tag(&act, &[crate::verbs::CEILING]);
            set |= act.clicked();
            boxed(ui, &mut draft.bound, BOUND_HINT);
        },
    );
    theme::paint::section(ui, NEW);
    item(ui, WHO, WHO_HELP, &mut |ui| {
        boxed(ui, &mut draft.model, MODEL_HINT);
        boxed(ui, &mut draft.provider, PROVIDER_HINT);
    });
    item(
        ui,
        RATES,
        unpriceable.as_deref().unwrap_or(RATES_HELP),
        &mut |ui| {
            let act = button(ui, PRICE, unpriceable.is_none(), PRICE_HELP);
            crate::ui::act::tag(&act, &[crate::verbs::PRICE]);
            price |= act.clicked();
            boxed(ui, &mut draft.rates, RATES_HINT);
        },
    );
    theme::paint::section(ui, PRICED);
    if table.prices.rows.is_empty() {
        theme::paint::empty(ui, NO_ROWS);
    }
    let mut gone = None;
    for row in &table.prices.rows {
        laid(ui, &mut |ui| drop(title(ui, &row.said())), &mut |ui| {
            let off = button(ui, UNPRICE, true, UNPRICE_HELP);
            crate::ui::act::tag(&off, &[crate::verbs::PRICE]);
            if off.clicked() {
                gone = Some((row.provider.clone(), row.model.clone()));
            }
        });
    }
    if let Some((provider, name)) = gone {
        model.post_unprice(channel, &provider, &name);
    }
    if price {
        model.post_price(channel);
    }
    if set {
        model.post_ceiling(channel);
    }
    if lift {
        model.post_lift(channel);
    }
}

#[cfg(test)]
mod tests;
