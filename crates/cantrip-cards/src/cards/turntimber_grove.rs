use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, effects::target_creature_gets::<1, 1>, "When this land enters, target creature gets +1/+1 until end of turn.")
            .targets(&[targets::CREATURE]),
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
    ],
    ..oracle::TURNTIMBER_GROVE
};
