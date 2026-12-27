//! One static ability whose effect applies in several layers is one effect (CR 613.6): once it has begun to apply it goes on
//! applying in the later layers, "even if the ability generating the effect is removed during this process". A card writes it as
//! one `StaticDef` per layer, each later part marked `.continues()`; a part left unmarked is a second effect, which is lost when
//! the source loses its abilities in layer 6 though the first part has applied. Here every card's declarations are held to its
//! Oracle text: an unmarked static ability printed in the paragraph (one ability, CR 113.2c) of an effect that has begun by then
//! fails.
//!
//! An effect has begun by the time its source can lose its abilities if its first part is of a layer before 6, or is itself the
//! "loses all abilities" that takes its source's. An effect that begins in layer 6 any other way has no such moment: whatever
//! takes its source's abilities there is applied first (CR 613.8a), and then no part of it applies, marked or not.

use cantrip_api::*;

/// The words of `text`, for telling which paragraph a static ability's own wording is from.
fn words(text: &str) -> std::collections::HashSet<String> {
    text.split(|c: char| !(c.is_alphanumeric() || "{}+-/\u{2212}'".contains(c)))
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

/// The paragraphs of `card`'s text that `text` shares the most words with: one, or several that say it as well.
fn paragraphs_of(card: &CardDef, text: &str) -> Vec<usize> {
    let said = words(text);
    let shared: Vec<usize> = card.text.split('\n').map(|p| words(p).intersection(&said).count()).collect();
    let best = shared.iter().copied().max().unwrap_or(0);
    (0..shared.len()).filter(|&i| shared[i] == best).collect()
}

/// The unmarked parts of `card`: each static ability that begins an effect of its own in the paragraph of one that has begun
/// before layer 6 is done, in a later layer or beside its "loses all abilities".
fn unmarked(card: &CardDef) -> Vec<String> {
    let mut found = Vec::new();
    for (i, first) in card.statics.iter().enumerate().filter(|(_, s)| !s.continues) {
        let first_in = paragraphs_of(card, first.text);
        for (j, other) in card.statics.iter().enumerate().filter(|&(j, s)| j != i && !s.continues) {
            let begun = first.layer < Layer::Ability && first.layer < other.layer
                || first.loses_all && (first.layer < other.layer || first.layer == other.layer && i < j);
            if begun && paragraphs_of(card, other.text).iter().any(|p| first_in.contains(p)) {
                found.push(format!("{}: {:?} \"{}\" is part of the effect that begins with {:?} \"{}\"", card.name, other.layer, other.text, first.layer, first.text));
            }
        }
    }
    found
}

#[test]
fn a_later_part_of_an_effect_is_marked_as_one() {
    let table = CardTable::new(cantrip_cards::all());
    let wrong: Vec<String> = table.cards.iter().flat_map(|c| unmarked(c)).collect();
    assert!(
        wrong.is_empty(),
        "static abilities to mark `.continues()`, after the part before them (CR 613.6):\n{}",
        wrong.join("\n")
    );
}
