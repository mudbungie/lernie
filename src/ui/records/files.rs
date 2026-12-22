//! **The sentence a bounded preview is said in.** The listing itself is the files tab's (`crate::ui::pane::files`,
//! bl-4124); the preview's sentence is shared with the step drill-in's two
//! capture logs ([`super::drill`]), which are the same bounded reading.

use crate::reply::files::Preview;

/// A bounded preview as text — the server's three classes, and the rung-3
/// word painted as itself. Shared with the drill-in's two capture logs
/// ([`super::drill`]), which are the same bounded reading.
pub fn previewed(preview: &Preview) -> String {
    match preview {
        Preview::Text(text) => text.clone(),
        Preview::Truncated { text, size } => format!("{text}\n… {size} bytes in all"),
        Preview::Binary { size } => format!("binary — {size} bytes"),
        Preview::Unknown(word) => {
            format!("a {word:?} preview, which this version of lernie cannot show")
        }
    }
}
