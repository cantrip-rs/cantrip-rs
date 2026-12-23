use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_PLAYER_SACRIFICES_A_PERMANENT,
        effects::damage_first_target::<1>,
        "Whenever a player sacrifices a permanent, this creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::MAYHEM_DEVIL
};
