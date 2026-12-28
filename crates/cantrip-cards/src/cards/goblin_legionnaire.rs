use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{R}").and(SACRIFICE_THIS),
            effects::damage_first_target::<2>,
            "{R}, Sacrifice this creature: It deals 2 damage to any target.",
        )
        .targets(&[targets::ANY]),
        ability(
            cost("{W}").and(SACRIFICE_THIS),
            prevention::prevent_the_next_damage_to_first_target::<2>,
            "{W}, Sacrifice this creature: Prevent the next 2 damage that would be dealt to any target this turn.",
        )
        .targets(&[targets::ANY]),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE
        .text("Prevent the next 2 damage that would be dealt to any target this turn.")],
    ..oracle::GOBLIN_LEGIONNAIRE
};
