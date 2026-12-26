use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::OPPONENT.labelled("Opponent who gains control of the permanent"),
            target(targets::permanent_you_control_filter).labelled("Permanent you control for that opponent to gain control of"),
        ],
        effects::target_opponent_gains_control_of_target,
    ),
    ..oracle::HARMLESS_OFFERING
};
