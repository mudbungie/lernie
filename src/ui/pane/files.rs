//! **The files tab's list**: every file the server lists for the selected
//! conversation, grouped by where it lives, each a door onto its text
//! (bl-4124; DESIGN §4.53).
//!
//! # Three reads, and the list is all of what they answer
//!
//! - **`files`** walks the conversation's worktree — its goal, its soul, its
//!   summaries, its skills and whatever it wrote there. A file is one item's
//!   line under the directory that holds it.
//! - **`governing`** names the config commit the conversation runs under and
//!   the paths its tree holds. While it follows a lineage those are that
//!   lineage's tip, which `config` reads by `lineage` and `path`.
//! - **`lineages`** lists the workspace's other config lineages. With the
//!   workspace's own provider file and the server's two globals, that is
//!   every destination `config` takes that a listing or a constant names.
//!
//! # What is listed and cannot be opened says why, once
//!
//! A conversation held on its fork commit by diverged lineages governs from
//! a commit no lineage tips at, and `config` addresses a file by lineage
//! only: its paths are listed and are not doors ([`HELD`]). Where the work
//! lands outside the worktree the server names the directory and lists
//! nothing in it ([`elsewhere`]). Neither is faked.

use std::collections::BTreeMap;

use crate::reply::files::FileRow;
use crate::reply::governing::{Governance, Governing};
use crate::ui::records::{
    EMPTY_WORKTREE, NO_WORKTREE, NOT_ANSWERED_FILES, TRUNCATED, spine::NOT_ANSWERED_GOVERNING,
};
use crate::ui::{FileAt, Model, theme};
use crate::verbs::Where;

/// The three sections' words.
pub const WORKTREE: &str = "worktree";
pub const GOVERNING: &str = "governing config";
pub const SETTINGS: &str = "workspace and server settings";
/// What a file's door does.
pub const OPEN_HELP: &str = "shows this file's text here, in place of the list";
/// What the worktree's top directory is called.
pub const TOP: &str = "top level";
/// Said under a governing commit no lineage tips at.
pub const HELD: &str = "listed only: the server reads a config file by its lineage, and this \
                        commit is no lineage's tip";
/// The two items the settings section always carries.
pub const WORKSPACE: &str = "this workspace's providers";
pub const SERVER: &str = "the server's own";

/// Paint the list and take the clicks on it.
pub fn render(ui: &mut egui::Ui, model: &mut Model) {
    let mut picked = None;
    worktree(ui, model, &mut picked);
    governing(ui, model, &mut picked);
    settings(ui, model, &mut picked);
    if let Some(file) = picked {
        model.open_file(file);
    }
}

/// **Where the work lands when that is not the worktree**, as the one
/// sentence the listing owes about it: the server names the directory and
/// no read lists it.
pub fn elsewhere(dir: &str) -> String {
    format!("its work lands in {dir}, which the server names and does not list")
}

/// **The walked rows as directories of files**, in path order: each
/// directory that holds a file or was walked, with the files directly in
/// it. The top directory's key is empty.
pub fn grouped(rows: &[FileRow]) -> BTreeMap<String, Vec<FileRow>> {
    let mut dirs: BTreeMap<String, Vec<FileRow>> = BTreeMap::new();
    for row in rows {
        if row.dir {
            dirs.entry(row.path.clone()).or_default();
        } else {
            let parent = row.path.rsplit_once('/').map_or("", |(dir, _)| dir);
            dirs.entry(parent.to_owned()).or_default().push(row.clone());
        }
    }
    dirs
}

/// A file's name without the directory it is listed under.
fn leaf(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// The worktree: one item per directory, a door per file with its size.
fn worktree(ui: &mut egui::Ui, model: &Model, picked: &mut Option<FileAt>) {
    theme::paint::section(ui, WORKTREE);
    let Some(answer) = model.records.files.as_ref() else {
        theme::paint::empty(ui, NOT_ANSWERED_FILES);
        return;
    };
    if let Some(dir) = &answer.working_dir {
        theme::paint::detail(ui, &elsewhere(dir), theme::INK_WEAK);
    }
    let Some(listing) = &answer.listing else {
        theme::paint::empty(ui, NO_WORKTREE);
        return;
    };
    if listing.rows.is_empty() {
        theme::paint::empty(ui, EMPTY_WORKTREE);
    }
    for (dir, files) in grouped(&listing.rows) {
        let title = if dir.is_empty() {
            TOP.to_owned()
        } else {
            format!("{dir}/")
        };
        theme::paint::laid(
            ui,
            &mut |ui| {
                theme::paint::title(ui, &title);
                for row in &files {
                    let size = format!("{} B", row.size);
                    if door(ui, leaf(&row.path), &size) {
                        *picked = Some(FileAt::Worktree(row.path.clone()));
                    }
                }
            },
            &mut |_| {},
        );
    }
    if listing.truncated {
        theme::paint::detail(ui, TRUNCATED, theme::accent(theme::State::Annotation));
    }
}

/// **One file's line**: its name as a door, set in under the title of the
/// item that holds it, and one weak fact beside it. Answers whether it was
/// clicked.
fn door(ui: &mut egui::Ui, name: &str, fact: &str) -> bool {
    ui.horizontal(|ui| {
        ui.add_space(theme::space::S);
        let door = theme::paint::tab(ui, name, theme::INK, OPEN_HELP);
        ui.colored_label(theme::INK_FAINT, fact);
        door.clicked()
    })
    .inner
}

/// The config commit that governs: the server's sentence about it, and its
/// paths — doors while it follows a lineage, listed only while it is held.
fn governing(ui: &mut egui::Ui, model: &Model, picked: &mut Option<FileAt>) {
    theme::paint::section(ui, GOVERNING);
    let (Some(config), Some(aim)) = (model.records.governing.as_ref(), model.aim.as_ref()) else {
        theme::paint::empty(ui, NOT_ANSWERED_GOVERNING);
        return;
    };
    theme::paint::laid(
        ui,
        &mut |ui| {
            theme::paint::title(ui, &config.label());
            match &config.governance {
                Governance::Follows(lineage) => {
                    let found = lineage_doors(ui, &aim.address, lineage, &config.files);
                    *picked = found.or(picked.take());
                }
                Governance::Held { .. } => held(ui, config),
            }
        },
        &mut |_| {},
    );
    for row in model.lineages.iter().flatten() {
        if config.governance == Governance::Follows(row.name.clone()) {
            continue;
        }
        theme::paint::laid(
            ui,
            &mut |ui| {
                theme::paint::title(ui, &row.line());
                let found = lineage_doors(ui, &aim.address, &row.name, &row.files);
                *picked = found.or(picked.take());
            },
            &mut |_| {},
        );
    }
}

/// A held commit's paths, as words, and why they are not doors.
fn held(ui: &mut egui::Ui, config: &Governing) {
    for path in &config.files {
        theme::paint::detail(ui, path, theme::INK_WEAK);
    }
    theme::paint::detail(ui, HELD, theme::INK_FAINT);
}

/// A door per path on one lineage's tip. Answers the one clicked.
fn lineage_doors(
    ui: &mut egui::Ui,
    workspace: &str,
    lineage: &str,
    paths: &[String],
) -> Option<FileAt> {
    let mut picked = None;
    for path in paths {
        if door(ui, path, "") {
            picked = Some(FileAt::Config(Where::Branch {
                workspace: workspace.to_owned(),
                lineage: lineage.to_owned(),
                path: path.clone(),
            }));
        }
    }
    picked
}

/// The workspace's own provider file and the server's two globals: the
/// destinations `config` takes that no listing has to name.
fn settings(ui: &mut egui::Ui, model: &Model, picked: &mut Option<FileAt>) {
    theme::paint::section(ui, SETTINGS);
    let Some(aim) = model.aim.as_ref() else {
        return;
    };
    let brazen = Where::Brazen {
        workspace: aim.address.clone(),
    };
    for (title, files) in [
        (WORKSPACE, vec![brazen]),
        (SERVER, vec![Where::LitanyModels, Where::Cadence]),
    ] {
        theme::paint::laid(
            ui,
            &mut |ui| {
                theme::paint::title(ui, title);
                for at in &files {
                    if door(ui, &at.label(), "") {
                        *picked = Some(FileAt::Config(at.clone()));
                    }
                }
            },
            &mut |_| {},
        );
    }
}

#[cfg(test)]
mod tests;
