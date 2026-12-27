use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R).by(mana::add_and_hurt::<{ Mana::R as u8 }, 1, 1>), "{T}: Add {R}. This land deals 1 damage to you."),
        // "Activate only if there are seven or more cards in your graveyard": checked when the ability is activated (CR 602.5),
        // before the costs are paid, so this land is not yet in the graveyard when it is counted.
        ability(
            cost("{R}").and(TAP).and(SACRIFICE_THIS),
            effects::damage_first_target::<2>,
            "Threshold — {R}, {T}, Sacrifice this land: It deals 2 damage to any target. Activate only if there are seven or more cards in your graveyard.",
        )
        .targets(&[targets::ANY])
        .condition(cantrip_mechanics::you_have_threshold),
    ],
    ..oracle::BARBARIAN_RING
};
