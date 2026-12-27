use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G).by(mana::add_and_hurt::<{ Mana::G as u8 }, 1, 1>), "{T}: Add {G}. This land deals 1 damage to you."),
        // "Activate only if there are seven or more cards in your graveyard": checked when the ability is activated (CR 602.5),
        // before the costs are paid, so this land is not yet in the graveyard when it is counted.
        ability(
            cost("{G}").and(TAP).and(SACRIFICE_THIS),
            effects::target_creature_gets::<3, 3>,
            "Threshold — {G}, {T}, Sacrifice this land: Target creature gets +3/+3 until end of turn. Activate only if there are seven or more cards in your graveyard.",
        )
        .targets(&[targets::CREATURE])
        .condition(cantrip_mechanics::you_have_threshold),
    ],
    ..oracle::CENTAUR_GARDEN
};
