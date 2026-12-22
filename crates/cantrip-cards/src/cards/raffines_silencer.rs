use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::this_connives,
            "When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)",
        ),
        triggered(
            triggers::THIS_DIES,
            effects::target_creature_gets_minus_x_x_for_this_power,
            "When this creature dies, target creature an opponent controls gets -X/-X until end of turn, where X is this creature's power.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::RAFFINES_SILENCER
};
