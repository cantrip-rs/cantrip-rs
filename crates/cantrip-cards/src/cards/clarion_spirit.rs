use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast your second spell each turn, create a 1/1 white Spirit creature token with flying." (CR 603.2, 111.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_SECOND_SPELL,
        tokens::create_a_white_flying_spirit,
        "Whenever you cast your second spell each turn, create a 1/1 white Spirit creature token with flying.",
    )],
    ..oracle::CLARION_SPIRIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
