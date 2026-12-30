use cantrip_api::*;
use cantrip_mechanics::{history, regenerate};
use cantrip_oracle as oracle;

/// "Activate only if this creature blocked or was blocked by a blue creature this turn."
/// The history helpers return the creatures that blocked this one, or that this one blocked,
/// this turn. Either direction counts, so the troll checks both lists (CR 509.1h).
fn blocked_or_was_blocked_by_a_blue_creature_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let blue = q.words(asker.source).color(Color::Blue);
    history::creatures_blocked_by_this_turn(q, asker.source)
        .into_iter()
        .chain(history::creatures_that_blocked_this_turn(q, asker.source))
        .any(|id| q.chars(id).colors.has(blue))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}"), regenerate::this_effect, "{U}: Regenerate this creature. Activate only if this creature blocked or was blocked by a blue creature this turn.")
        .condition(blocked_or_was_blocked_by_a_blue_creature_this_turn)],
    ..oracle::SEA_TROLL
};
