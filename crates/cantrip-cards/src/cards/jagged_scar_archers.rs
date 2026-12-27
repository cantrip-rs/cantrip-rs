use cantrip_api::*;
use cantrip_mechanics::{fight, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_subtype_you_control::<{ lands::sub(Subtype::Elf) }>,
        "Jagged-Scar Archers's power and toughness are each equal to the number of Elves you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[ability(
        TAP,
        fight::this_deals_its_power_to_first_target,
        "{T}: This creature deals damage equal to its power to target creature with flying.",
    )
    .targets(&[targets::CREATURE_WITH_FLYING])],
    ..oracle::JAGGED_SCAR_ARCHERS
};
