use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{3}, {T}, Sacrifice another creature or artifact: Draw a card." (CR 602.2, 118.3): the cost has the mana, the tap and a
/// sacrifice of a creature or artifact other than Thraxodemon itself.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP).and(sacrifice(1, targets::filters::another_creature_or_artifact)),
        effects::draw_a_card,
        "{3}, {T}, Sacrifice another creature or artifact: Draw a card.",
    )],
    ..oracle::THRAXODEMON
};
