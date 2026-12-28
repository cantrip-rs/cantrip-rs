use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(sacrifice(1, targets::filters::creature)),
        prevention::prevent_the_next_damage_to_first_target::<1>,
        "{W}, Sacrifice a creature: Prevent the next 1 damage that would be dealt to any target this turn.",
    )
    .targets(&[targets::ANY])],
    granted_preventions: &[prevention::ANY_DAMAGE
        .text("Prevent the next 1 damage that would be dealt to any target this turn.")],
    ..oracle::CAREGIVER
};
