use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, destroy target creature an opponent controls that was dealt damage this turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS_THAT_WAS_DEALT_DAMAGE_THIS_TURN]),
    ],
    ..oracle::FATHOM_FLEET_CUTTHROAT
};
