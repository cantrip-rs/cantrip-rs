use cantrip_api::*;
use cantrip_mechanics::{effects, soulshift, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            SACRIFICE_THIS,
            effects::target_creature_you_control_gains_protection_from_chosen_color,
            "Sacrifice this creature: Target creature you control gains protection from the color of your choice until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        soulshift::trigger::<3>("Soulshift 3"),
    ],
    ..oracle::MOONLIT_STRIDER
};
