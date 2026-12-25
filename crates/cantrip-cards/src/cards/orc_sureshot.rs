use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(ANOTHER_CREATURE_YOU_CONTROL_ENTERS, effects::target_creature_gets::<-1, -1>, "Whenever another creature you control enters, target creature an opponent controls gets -1/-1 until end of turn.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::ORC_SURESHOT
};
