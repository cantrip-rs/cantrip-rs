use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
        effects::may_return_first_target_to_hand,
        "Whenever a creature an opponent controls dies, you may return target artifact card from your graveyard to your hand.",
    )
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::GLISSA_THE_TRAITOR
};
