use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you draw your second card each turn, create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add
/// {C}."" (CR 121.1, 603.2, 111.1). Flying comes from the content JSON.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::YOU_DRAW_YOUR_SECOND_CARD,
        tokens::create_an_eldrazi_spawn,
        "Whenever you draw your second card each turn, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::EMRAKULS_MESSENGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
