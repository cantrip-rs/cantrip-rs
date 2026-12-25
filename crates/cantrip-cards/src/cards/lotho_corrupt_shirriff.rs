use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "... you lose 1 life and create a Treasure token." "You" is the ability's controller, whoever cast the second spell
/// (CR 109.5, 603.3a): `tokens::lose_one_life_and_create_a_treasure` for that player.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        // Any player's second spell, counted from the turn's start, so spells cast before Lotho entered count (the ruling).
        triggers::A_PLAYER_CASTS_THEIR_SECOND_SPELL,
        |g, item| tokens::lose_one_life_and_create_a_treasure(g, item.controller),
        "Whenever a player casts their second spell each turn, you lose 1 life and create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )],
    ..oracle::LOTHO_CORRUPT_SHIRRIFF
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
