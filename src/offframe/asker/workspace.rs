//! **The questions that name one workspace**, asked of the aimed workspace.
//!
//! Split from [`super`] at the design-time budget on the seam that module's
//! own doc already draws (`crate::verbs::Verb::addresses_a_workspace`): a
//! question with no workspace field goes down every channel this box holds and
//! its pane is the union, and a question with one goes down the aimed workspace's
//! alone. This is the second, and it is where six panes' reads nest — which is
//! why it is the half that grows.
//!
//! **A pane that asks at BOTH widths appears here AND in [`super::fanned`]**,
//! and that is a fact about its ops rather than a special case: the ball pane
//! reads `balls` and `board` of every channel and `workspace-balls` and
//! `marks` of the aimed workspace, from one standing (DESIGN §4.31).

use std::path::Path;

use super::{aimed, asked, down, read};
use crate::state::{Link, Open};
use crate::ui::Channel;

/// **The questions that name one workspace**, asked of the aimed workspace.
pub(super) fn ask(
    link: &Link,
    root: &Path,
    standing: &crate::state::Standing,
    channel: &Channel,
    aim: &crate::ui::Aim,
) {
    aimed(
        link,
        root,
        channel,
        &crate::verbs::conversations(aim.address.clone()),
    );
    tuning(link, root, standing, channel, aim);
    // **And the ball pane's other two are AIMED** (bl-d2af), on the roles
    // read's own terms: the workspace the operator is looking at is asked what
    // balls it holds and which branch it tracks them on, while the same pane
    // stands. One pane, two widths, because that is what its four ops are.
    if standing.standing(&Open::Board) {
        aimed(
            link,
            root,
            channel,
            &crate::verbs::workspace_balls(aim.address.clone()),
        );
        aimed(
            link,
            root,
            channel,
            &crate::verbs::marks(aim.address.clone()),
        );
    }
    fleet(link, root, standing, channel, aim);
    // **The machines stand on their pane** (bl-e53c), on the provider table's
    // own terms and for a sharper form of its reason: a row's presence is true
    // only at the instant the server answered it, so the read that says a foot
    // is connected is worth nothing unless it is asked again.
    if standing.standing(&Open::Clients) {
        aimed(
            link,
            root,
            channel,
            &crate::verbs::clients(aim.address.clone()),
        );
    }
    // **The pending offers stand on their page** (DESIGN §4.51): a device
    // claiming and dialling moves a row with nothing asked here.
    if standing.standing(&Open::Offers) {
        aimed(
            link,
            root,
            channel,
            &crate::verbs::offers(aim.address.clone()),
        );
    }
    config(link, root, standing, channel, aim);
}

/// **The workspace's roles, and the tuning pane's offerings**: what each provider
/// row its rows and its draft name offer (bl-b7d9).
///
/// **The roles stand on the aim, not on the pane** (bl-d74b): the rule's
/// selectors paint the worker role's provider, model, effort and priority on
/// every window aimed at a workspace, and a selector that read a fact only while a
/// pane two gestures away was open would be a selector that is usually blank.
/// It is one config-file read per pass; the offerings below still stand on
/// the pane alone, because each is a provider listing.
///
/// The offerings stand beside the roles rather than being posted as the login
/// pane posts its one: the rows to ask about ARE the standing roles answer, so
/// the question set is derived on every settle and no ledger of who has been
/// asked exists to drift. Each answer is stamped with its row, because the
/// reply names none ([`Link::offering`]).
fn tuning(
    link: &Link,
    root: &Path,
    standing: &crate::state::Standing,
    channel: &Channel,
    aim: &crate::ui::Aim,
) {
    // **The provider table stands on the aim** (bl-7a77), as the roles read
    // does (bl-d74b): the start's hint names what the worker's row in it
    // lacks, and the rule's effort and priority stand on its capability
    // flags, before any pane is opened. It stood on the login pane first
    // (bl-e3c5); what stands there now is the SIGN-IN CATALOG (bl-8c03), the
    // one read here whose standing buys something — a credential lands while
    // the operator looks, and the row that said *not signed in* says otherwise
    // on the next beat. A second read and not a filter on the table, because
    // the table no longer holds the rows a sign-in exists for (REMOTE §9.27).
    // The run's own lines are the held lane's (`crate::offframe::signin`).
    let mut asks = vec![
        crate::verbs::roles(aim.address.clone()),
        crate::verbs::providers(aim.address.clone()),
    ];
    if standing.standing(&Open::Login(standing.signin())) {
        asks.push(crate::verbs::catalog(aim.address.clone()));
    }
    for ask in &asks {
        aimed(link, root, channel, ask);
    }
    let Some(providers) = standing.tuned() else {
        return;
    };
    for provider in providers {
        match asked(
            root,
            &crate::verbs::models(aim.address.clone(), provider.clone()),
        ) {
            Ok(stream) => {
                for frame in stream {
                    link.offering(channel, provider, crate::reply::read(&frame));
                }
            }
            Err(reach) => read(link, Err(reach), channel),
        }
    }
}

/// **The two reads about what a workspace's agents did** (bl-a43a), on the
/// roles read's own terms and for the trail's reason: both are DERIVED when
/// asked, so what they say is only ever true of the moment they were asked.
/// The attempts stand with the agents page; what the agents changed stands
/// with the balls page, where the acts on a change are (DESIGN §4.48 item 10).
///
/// Its own function rather than a third `if` in [`ask`], which is at the
/// hundred-line budget clippy holds it to.
fn fleet(
    link: &Link,
    root: &Path,
    standing: &crate::state::Standing,
    channel: &Channel,
    aim: &crate::ui::Aim,
) {
    if standing.standing(&Open::Fleet) {
        aimed(
            link,
            root,
            channel,
            &crate::verbs::science(aim.address.clone()),
        );
    }
    if standing.standing(&Open::Board) {
        aimed(
            link,
            root,
            channel,
            &crate::verbs::work_diff(aim.address.clone()),
        );
    }
}

/// **The config pane's three reads, and the one whose subject is a CHANNEL**
/// (bl-5c53). The lineage listing carries the aim's workspace and is routed by
/// it like every other aimed read. The file read is routed by it only for the
/// two destinations that name one: litany's globals and yog's own cadence file
/// belong to the SERVER, so what they address is the channel the window is
/// aimed at — asked here the way a roster is, by name, rather than falling
/// through to the default server (DESIGN §4.30).
///
/// **The staged proposals stand beside them** (bl-a1d6), at the depth of the
/// row the pane has named: one op at two depths, so naming a row deepens this
/// read rather than posting a second one.
///
/// Its own function for [`fleet`]'s reason: [`ask`] is at the hundred-line
/// budget clippy holds it to.
fn config(
    link: &Link,
    root: &Path,
    standing: &crate::state::Standing,
    channel: &Channel,
    aim: &crate::ui::Aim,
) {
    if !standing.standing(&Open::Config(standing.at(), standing.named())) {
        return;
    }
    for ask in [
        crate::verbs::lineages(aim.address.clone()),
        crate::verbs::proposals(aim.address.clone(), standing.named()),
    ] {
        aimed(link, root, channel, &ask);
    }
    if let Some(at) = standing.at() {
        let gesture = crate::verbs::config(&at);
        if at.addresses_a_workspace() {
            aimed(link, root, channel, &gesture);
        } else {
            read(link, down(link, root, channel, &gesture), channel);
        }
    }
}
