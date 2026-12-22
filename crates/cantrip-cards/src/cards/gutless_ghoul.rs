use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

/// "{1}, Sacrifice a creature: You gain 2 life." An activated ability that uses the stack (CR 602.2b): the creature is sacrificed
/// as the cost is paid (CR 701.21a), and the life is gained as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, filters::creature)),
        effects::gain_life_amount::<2>,
        "{1}, Sacrifice a creature: You gain 2 life.",
    )],
    ..oracle::GUTLESS_GHOUL
};
