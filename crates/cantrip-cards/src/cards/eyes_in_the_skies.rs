use cantrip_api::*;
use cantrip_mechanics::{populate, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], populate::create_a_bird_then_populate),
    ..oracle::EYES_IN_THE_SKIES
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
