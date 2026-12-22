//! **The aimed workspace's half of the balls page** (bl-d2af): what this workspace holds,
//! what each of them has cost, and the branch its `bl` verbs track on.
//!
//! Two ops, both naming a workspace, so both are the tuning pane's shape
//! rather than the board's: they stand while this pane is open and are retired
//! when the aim moves (`crate::ui::model::board`). It is a section of the
//! board rather than a pane of its own because *the board* and *what this workspace
//! holds* are one question asked at two widths, and two panes would put them
//! on two screens.
//!
//! **Its rows are where three of the pane's five acts hang** (bl-f7ae): every
//! field an act on an existing ball carries — the project its verbs run in,
//! the id, and the workspace whose name they stamp — is on this section's own row
//! or on the workspace it is about, so the block a row opens ([`acts`]) derives
//! nothing.
//!
//! **Every emptiness gets its own sentence**, which is the rule the records
//! pane states and this section has four of: no workspace aimed at, a workspace not yet
//! answered about, a workspace that answered and holds nothing, and a workspace whose
//! branch is the only thing that came back. Painting one sentence over all
//! four would say *this workspace holds nothing* about a workspace nobody has asked.

use crate::reply::balls::BoundBall;
use crate::ui::{Model, theme};

use super::acts;

/// What it says with no workspace aimed at.
pub const UNAIMED: &str = "aim at a workspace to see the balls it holds";
/// What it says about a workspace nobody has been answered about yet.
pub const NOT_ANSWERED: &str = "waiting to hear what this workspace holds";
/// The head over the aimed workspace's own balls.
pub const HELD: &str = "held by workspace";
/// The filing row.
pub const NEW: &str = "a new ball";
/// What it says about a workspace that answered and holds none.
pub const NOTHING: &str = "this workspace holds no balls";

/// Paint the section, and take the clicks on it: the ones that open the
/// authoring block on one of its rows, and the acts a finished change earns
/// on the row of the ball it changes (`crate::ui::fleet::candidates`).
///
/// **The block's controls cross no wire**, so none of them carries a parity
/// token (§4.20). The acts themselves are [`acts`]'s.
pub fn render(ui: &mut egui::Ui, model: &mut Model) {
    use crate::ui::fleet::candidates;
    use theme::paint::{button, detail, empty, item, laid, section, title};
    let Some(aim) = model.aim.clone() else {
        section(ui, HELD);
        empty(ui, UNAIMED);
        return;
    };
    section(ui, &format!("{HELD} {}", aim.address));
    let tracked = model.marks.as_deref().map(tracking).unwrap_or_default();
    let mut filing = false;
    item(ui, NEW, &tracked, &mut |ui| {
        filing |= button(ui, acts::FILE, true, acts::FILE_HELP).clicked();
    });
    if filing {
        model.begin_filing();
    }
    let work = model.work.clone().unwrap_or_default();
    if !work.is_empty() {
        candidates::words(ui, &mut model.trying);
    }
    let trying = model.trying.clone();
    let mut fired = None;
    let held = model.holding.clone();
    match held.as_deref() {
        None => drop(empty(ui, NOT_ANSWERED)),
        Some([]) => drop(empty(ui, NOTHING)),
        Some(_) => {}
    }
    let rows = held.unwrap_or_default();
    for row in &rows {
        let of = |diff: &&crate::reply::diff::Diff| diff.ball_id == row.id;
        // **The ball's own claim rides its row**: what it changed under
        // what it cost, and the spread beside the act on the ball.
        let own = work.iter().filter(of).find(|diff| diff.handle.is_none());
        let mut said = vec![super::cost(&row.spend)];
        said.extend(own.map(candidates::said));
        let mut acting = false;
        laid(
            ui,
            &mut |ui| {
                title(ui, &bound(row));
                detail(ui, &said.join("\n"), theme::INK_WEAK);
            },
            &mut |ui| {
                acting |= button(ui, acts::ACT, true, acts::ACT_HELP).clicked();
                if let Some(own) = own {
                    candidates::acts(ui, &trying, own, &mut fired);
                }
            },
        );
        if acting {
            model.begin_amending(row);
        }
        for attempt in work.iter().filter(of).filter(|diff| diff.handle.is_some()) {
            candidates::change(ui, &trying, attempt, &mut fired);
        }
    }
    // **A change to a ball this listing does not hold is still a change
    // waiting**: its row stands after the held ones, under its own ball's id.
    let loose = |diff: &&crate::reply::diff::Diff| !rows.iter().any(|row| row.id == diff.ball_id);
    for diff in work.iter().filter(loose) {
        candidates::change(ui, &trying, diff, &mut fired);
    }
    if let Some(fired) = fired {
        candidates::spend(model, &aim.address, fired);
    }
}

/// **The branch this workspace tracks its tasks on.** Every agent tracks in a task
/// space of its own so two agents' churn never collides, and `balls/tasks` is
/// the project's shared board — which is why the branch is worth a line: it is
/// how an operator tells the one from the other.
pub fn tracking(branch: &str) -> String {
    format!("tracking tasks on {branch}")
}

/// **One ball this workspace holds**: what it is, where its verbs run, and the name
/// they stamp. The badge rides where the server wrote one and is absent —
/// never blank — where the state needs none.
pub fn bound(row: &BoundBall) -> String {
    let mut said = vec![row.id.clone(), format!("[{}]", row.state)];
    if let Some(badge) = &row.badge {
        said.push(badge.clone());
    }
    said.push(format!("in {} as {}", row.project, row.owner));
    said.join("  ")
}

#[cfg(test)]
mod tests;
