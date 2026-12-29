use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::you_roll_a_die};
use cantrip_oracle as oracle;

/// "Whenever you roll one or more dice" (CR 603.2c, 706.1): once for the dice rolled together, however many they are.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DIE_ROLLED, you_roll_a_die),
        effects::damage_each_opponent_n::<1>,
        "Whenever you roll one or more dice, this creature deals 1 damage to each opponent.",
    )
    .once_per_batch()],
    ..oracle::BRAZEN_DWARF
};
