use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::target_creature_gets_and_gains_vigilance::<1, 1>,
            "When this land enters, target creature gets +1/+1 and gains vigilance until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
    ],
    ..oracle::SANDSTONE_BRIDGE
};
