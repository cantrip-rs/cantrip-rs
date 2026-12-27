use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::W).by(mana::add_and_hurt::<{ Mana::W as u8 }, 1, 1>), "{T}: Add {W}. This land deals 1 damage to you."),
        // "Activate only if there are seven or more cards in your graveyard": checked when the ability is activated (CR 602.5),
        // before the costs are paid, so this land is not yet in the graveyard when it is counted.
        ability(
            cost("{W}").and(TAP).and(SACRIFICE_THIS),
            effects::gain_life_amount::<4>,
            "Threshold — {W}, {T}, Sacrifice this land: You gain 4 life. Activate only if there are seven or more cards in your graveyard.",
        )
        .condition(cantrip_mechanics::you_have_threshold),
    ],
    ..oracle::NOMAD_STADIUM
};
