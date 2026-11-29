use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "... you lose 1 life and create a Treasure token." "You" is the ability's controller, whoever cast the second spell
/// (CR 109.5, 603.3a); the life is lost, not damage dealt (CR 119.3).
fn lose_life_and_create_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    tokens::create(g, item.controller, &tokens::TREASURE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        // Any player's second spell, counted from the turn's start, so spells cast before Lotho entered count (the ruling).
        triggers::A_PLAYER_CASTS_THEIR_SECOND_SPELL,
        lose_life_and_create_a_treasure,
        "Whenever a player casts their second spell each turn, you lose 1 life and create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )],
    ..oracle::LOTHO_CORRUPT_SHIRRIFF
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
