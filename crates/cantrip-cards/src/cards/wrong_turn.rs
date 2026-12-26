use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent gains control of target creature." (CR 611.2a, 613.1b): one that is attacking or blocking is removed from combat
/// (CR 506.4), unless that opponent controlled it already.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::OPPONENT.labelled("Opponent who gains control of the creature"),
            targets::CREATURE.labelled("Creature that opponent gains control of"),
        ],
        effects::target_opponent_gains_control_of_target,
    ),
    ..oracle::WRONG_TURN
};
