use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_player_skips_their_next_combat_phase,
        "When this creature enters, target opponent skips their next combat phase.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::STONEHORN_DIGNITARY
};
