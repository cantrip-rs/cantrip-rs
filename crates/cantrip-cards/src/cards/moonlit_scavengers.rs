use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS, you_control_an_artifact_or_enchantment};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, if you control an artifact or enchantment, return target creature an opponent controls to its owner's hand.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
    .condition(you_control_an_artifact_or_enchantment)],
    ..oracle::MOONLIT_SCAVENGERS
};
