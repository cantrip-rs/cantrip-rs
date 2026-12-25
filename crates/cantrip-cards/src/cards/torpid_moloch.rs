use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(3, targets::filters::land),
        effects::this_loses_until_end_of_turn::<{ Keywords::of(&[Keyword::Defender]).0 }>,
        "Sacrifice three lands: This creature loses defender until end of turn.",
    )],
    ..oracle::TORPID_MOLOCH
};
