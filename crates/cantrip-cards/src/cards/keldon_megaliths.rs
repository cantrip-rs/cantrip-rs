use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        ability(
            cost("{1}{R}").and(TAP),
            effects::damage_first_target::<1>,
            "Hellbent \u{2014} {1}{R}, {T}: This land deals 1 damage to any target. Activate only if you have no cards in hand.",
        )
        .targets(&[targets::ANY])
        .condition(you_have_no_cards_in_hand),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::KELDON_MEGALITHS
};
