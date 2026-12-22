use cantrip_api::*;
use cantrip_mechanics::{effects, targets, unearth};
use cantrip_oracle as oracle;

/// "{1}, {T}, Sacrifice another artifact: Draw a card." The sacrifice is part of the cost (CR 602.2, 118.3); "another" keeps the
/// Chronomancer itself, an artifact, from paying it (CR 109.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(TAP).and(sacrifice(1, targets::filters::another_artifact)),
            |g, item| effects::draw(g, item, 1),
            "Atomic Transmutation — {1}, {T}, Sacrifice another artifact: Draw a card.",
        ),
        unearth::ability(mana("{2}{B}"), "Unearth {2}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::CHRONOMANCER
};
