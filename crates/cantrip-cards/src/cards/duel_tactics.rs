use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target_and_a_creature_cant_block_this_turn::<1>),
    ways: &[flashback::way(cost("{1}{R}"), "Flashback {1}{R}")],
    ..oracle::DUEL_TACTICS
};
