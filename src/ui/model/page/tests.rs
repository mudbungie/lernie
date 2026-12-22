//! The pages: which one stands is read off the panes' own fields, a page is
//! opened by its word where it has one, and the mark's door reopens the last.

use super::{Group, Page};
use crate::test_support::window::seated;
use crate::ui::{Lookup, Model};

/// **Sixteen pages, three groups, every label distinct**, and each group's pages
/// are exactly the ones that name it.
#[test]
fn the_tree_is_sixteen_pages_under_three_groups_with_distinct_labels() {
    let labels: std::collections::BTreeSet<_> = Page::ALL.iter().map(|page| page.label()).collect();
    assert_eq!(labels.len(), Page::ALL.len());
    let grouped: Vec<Page> = Group::ALL.into_iter().flat_map(Group::pages).collect();
    assert_eq!(
        grouped,
        Page::ALL.to_vec(),
        "the groups walk the tree in order"
    );
    assert_eq!(Page::default(), Page::Seat(crate::settings::Page::Look));
    for page in Page::ALL {
        assert!(!page.help().is_empty(), "{page:?} says what it is about");
    }
}

/// **The page is derived**: each pane's field answers for its page, the
/// lookup for the rest, and nothing standing is no page.
#[test]
fn the_page_is_read_off_the_panes_own_fields() {
    let mut model = seated();
    assert_eq!(model.page(), None);
    model.begin_tuning();
    assert_eq!(model.page(), Some(Page::Roles));
    model.escape();
    model.begin_login();
    assert_eq!(model.page(), Some(Page::Providers));
    model.escape();
    model.begin_configuring();
    assert_eq!(model.page(), Some(Page::Config));
    model.escape();
    model.begin_clients();
    assert_eq!(model.page(), Some(Page::Clients));
    model.escape();
    model.begin_doctor();
    assert_eq!(model.page(), Some(Page::Doctor));
    model.escape();
    model.begin_offers();
    assert_eq!(model.page(), Some(Page::Offers));
    model.escape();
    for (word, page) in [
        (crate::ui::board::WORD, Page::Balls),
        (crate::ui::fleet::WORD, Page::Agents),
        (crate::ui::trail::WORD, Page::History),
        (crate::ui::prices::WORD, Page::Prices),
    ] {
        assert!(crate::ui::slash::fire(&mut model, word, ""), "/{word}");
        assert_eq!(model.page(), Some(page));
        assert_eq!(page.word(), Some(word));
        model.escape();
    }
    model.begin_trail();
    model.begin_clearing();
    assert_eq!(model.page(), Some(Page::History), "at either depth");
    model.uncover();
    model.lookup = Some(Lookup::Settings(Page::Register));
    assert_eq!(model.page(), Some(Page::Register));
    model.lookup = Some(Lookup::Commands);
    assert_eq!(model.page(), None, "another lookup is not a page");
}

/// **A page with a word is offered while its word is**: the workspace's
/// four, the offers and the doctor need what their words need, and the rest
/// are always.
#[test]
fn a_page_is_offered_exactly_while_its_word_is() {
    let aimed = seated();
    for page in Page::ALL {
        assert!(aimed.offers(page), "{page:?} with an aim");
    }
    let bare = Model::default();
    for page in Page::ALL {
        let expected = !matches!(
            page,
            Page::Roles
                | Page::Providers
                | Page::Config
                | Page::Clients
                | Page::Offers
                | Page::Agents
        );
        assert_eq!(bare.offers(page), expected, "{page:?} with nothing aimed");
    }
}

/// **Turning to a page opens it alone**, over whatever stood, by its word
/// where it has one — so a word's page posts what the word posts.
#[test]
fn turning_to_a_page_opens_it_alone_by_its_word() {
    let mut model = seated();
    model.begin_tuning();
    assert!(model.turn_to(Page::Seat(crate::settings::Page::Bar)));
    assert_eq!(model.tuning, None, "what stood went down");
    assert_eq!(
        model.lookup,
        Some(Lookup::Settings(Page::Seat(crate::settings::Page::Bar)))
    );
    assert!(model.turn_to(Page::Doctor));
    assert_eq!(model.page(), Some(Page::Doctor));
    assert!(!model.outbox.is_empty(), "the doctor's word posts its read");
    assert!(model.turn_to(Page::Roles));
    assert_eq!(model.page(), Some(Page::Roles));
    let mut bare = Model::default();
    assert!(!bare.turn_to(Page::Roles), "no aim, no roles");
    assert_eq!(bare.page(), None);
}

/// **The mark reopens the page last shown**, and *Seat › look* where that
/// page is not offered now.
#[test]
fn the_mark_reopens_the_last_page_or_look() {
    let mut model = seated();
    model.visited = Page::Clients;
    model.reopen_settings();
    assert_eq!(model.page(), Some(Page::Clients));
    let mut bare = Model {
        visited: Page::Clients,
        ..Model::default()
    };
    bare.reopen_settings();
    assert_eq!(bare.page(), Some(Page::default()));
}

/// **A workspace's gear opens the settings aimed at that workspace**: the
/// aim moves first, so the page that opens is about it — and what was held
/// about the workspace left goes with it.
#[test]
fn a_workspace_s_settings_open_aimed_at_that_workspace() {
    let there = seated().aim.expect("seated is aimed");
    let mut model = Model {
        aim: None,
        ..seated()
    };
    model.trying.goal = "typed about nothing".to_owned();
    assert!(model.open_workspace_settings(&there, Page::Agents));
    assert_eq!(model.trying.goal, "", "the aim moved, and the drafts went");
    assert_eq!(model.aim.as_ref(), Some(&there));
    assert_eq!(model.page(), Some(Page::Agents));
    assert_eq!(model.fleet.as_ref().map(|held| &held.at), Some(&there));
    assert!(model.open_workspace_settings(&there, Page::Balls));
    assert_eq!(model.page(), Some(Page::Balls));
}
