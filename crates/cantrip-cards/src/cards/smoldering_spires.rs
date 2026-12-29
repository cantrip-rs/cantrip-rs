use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, effects::first_target_cant_block_this_turn, "When this land enters, target creature can't block this turn.")
            .targets(&[targets::CREATURE]),
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
    ],
    ..oracle::SMOLDERING_SPIRES
};
