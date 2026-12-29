use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, effects::first_target_gains_flying, "When this land enters, target creature gains flying until end of turn.")
            .targets(&[targets::CREATURE]),
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
    ],
    ..oracle::SOARING_SEACLIFF
};
