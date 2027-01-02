use cantrip_api::*;
use cantrip_mechanics::{history, regenerate};
use cantrip_oracle as oracle;

/// "Activate only if this creature blocked or was blocked by a blue creature this turn" (CR 602.5b): blue as the block was made, the word
/// read through this card's text (CR 612.2).
fn blocked_or_was_blocked_by_a_blue_creature_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let blue = q.words(asker.source).color(Color::Blue);
    history::blocked_or_was_blocked_by_this_turn(q, asker.source, |other| other.colors().has(blue))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}"),
        regenerate::this_effect,
        "{U}: Regenerate this creature. Activate only if this creature blocked or was blocked by a blue creature this turn.",
    )
    .condition(blocked_or_was_blocked_by_a_blue_creature_this_turn)],
    ..oracle::SEA_TROLL
};
