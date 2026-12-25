use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ATTACKS_SUBJECT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_SUBJECT,
        effects::target_creature_blocks_this_attacker_this_combat_if_able,
        "Whenever this creature attacks, target creature defending player controls blocks it this combat if able.",
    )
    .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    ..oracle::AVALANCHE_TUSKER
};
