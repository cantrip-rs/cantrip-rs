use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_2_OR_LESS], tokens::destroy_first_target_then_investigate),
    ..oracle::FOUL_PLAY
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
