use cantrip_api::*;
use cantrip_mechanics::{effects, modular, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<3>),
    abilities: &[
        modular::TRIGGER,
        triggered(
            triggers::ANOTHER_ARTIFACT_YOU_CONTROL_ENTERS,
            effects::target_creature_gets::<-1, -1>,
            "Whenever another artifact you control enters, target creature an opponent controls gets -1/-1 until end of turn.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::ARCBOUND_CONDOR
};
