use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Mugging deals 2 damage to target creature. That creature can't block this turn." (CR 120.3, 509.1b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target_and_a_creature_cant_block_this_turn::<2>),
    ..oracle::MUGGING
};
