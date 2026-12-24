use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        effects::first_target_cant_block_this_turn,
        "Whenever you cast an instant or sorcery spell, target creature an opponent controls can't block this turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::SMELT_WARD_MINOTAUR
};
