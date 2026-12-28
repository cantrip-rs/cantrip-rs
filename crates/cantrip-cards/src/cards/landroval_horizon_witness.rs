use cantrip_api::*;
use cantrip_mechanics::targets::ATTACKING_CREATURE_WITHOUT_FLYING;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::TWO_OR_MORE_CREATURES_YOU_CONTROL_ATTACK_A_PLAYER,
        effects::first_target_gains_flying,
        "Whenever two or more creatures you control attack a player, target attacking creature without flying gains flying until end of turn.",
    )
    .targets(&[ATTACKING_CREATURE_WITHOUT_FLYING])],
    ..oracle::LANDROVAL_HORIZON_WITNESS
};
