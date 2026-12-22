//! `/seen`: a row only while the selected conversation asks.

use super::super::{fire, rows};
use crate::test_support::window::seated;
use crate::ui::Model;

/// The words of every row offered on `model`.
fn words(model: &Model) -> Vec<&'static str> {
    rows(model).into_iter().map(|row| row.word).collect()
}

/// **`/seen` is a row only while the selected conversation asks**, and it
/// fires that conversation's own `seen` (bl-23b2).
#[test]
fn seen_is_offered_while_the_conversation_asks_and_fires_its_own_gesture() {
    let mut model = seated();
    assert!(!words(&model).contains(&crate::verbs::SEEN.word));
    assert!(!fire(&mut model, crate::verbs::SEEN.word, ""));
    model.convs[0].attention = 1;
    assert!(words(&model).contains(&crate::verbs::SEEN.word));
    assert!(fire(&mut model, crate::verbs::SEEN.word, ""));
    assert_eq!(
        model.outbox.last().map(|posted| posted.envelope.clone()),
        Some(crate::verbs::seen(
            "home".to_owned(),
            "20260830T051200Z-a1b2".to_owned()
        ))
    );
    assert_eq!(
        crate::ui::slash::summary(crate::verbs::SEEN.word),
        Some(crate::ui::slash::rows::SEEN)
    );
}
