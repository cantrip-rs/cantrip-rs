use cantrip_api::*;
use cantrip_mechanics::{delayed, melee, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        melee::TRIGGER,
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            delayed::first_target_gains_its_delayed_ability_until_end_of_turn,
            "At the beginning of combat on your turn, another target creature you control gains melee until end of turn.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    delayed: &[melee::TRIGGER],
    ..oracle::FANG_OF_THE_PACK
};
