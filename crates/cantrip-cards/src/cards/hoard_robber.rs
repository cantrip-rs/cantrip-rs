use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        tokens::create_a_treasure,
        "Whenever this creature deals combat damage to a player, create a Treasure token.",
    )],
    ..oracle::HOARD_ROBBER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
