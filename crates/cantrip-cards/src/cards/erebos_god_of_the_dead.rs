use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, statics::opponents_cant_gain_life};
use cantrip_oracle as oracle;

/// Indestructible is a core keyword. "As long as your devotion to black is less than five, Erebos isn't a creature" is the
/// Gods' shared static (CR 700.5, 613.1d). "Your opponents can't gain life" is the static of CR 119.7. "{1}{B}, Pay 2 life: Draw
/// a card" is an activated ability whose cost includes paying life (CR 118.3, 119.4), and it draws one card (CR 121.1).
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ 1 << Color::Black as u8 }, 5>(
        "As long as your devotion to black is less than five, Erebos isn't a creature.",
    )],
    cant_gain_life: &[opponents_cant_gain_life],
    abilities: &[ability(
        cost("{1}{B}").and(life(2)),
        |g, item| effects::draw(g, item, 1),
        "{1}{B}, Pay 2 life: Draw a card.",
    )],
    ..oracle::EREBOS_GOD_OF_THE_DEAD
};
