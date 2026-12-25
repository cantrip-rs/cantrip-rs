use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, |q, source, event| triggers::permanent_enchanted_player_controls_enters(q, source, event, CardType::Land)),
        tokens::create_a_decayed_zombie,
        "Whenever a land enchanted player controls enters, you create a 2/2 black Zombie creature token with decayed.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_THE_RESTLESS_DEAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DECAYED];
