use cantrip_api::*;
use cantrip_mechanics::{effects, untapped_creature_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(3, untapped_creature_you_control),
        effects::each_opponent_loses_1_life,
        "Tap three untapped creatures you control: Each opponent loses 1 life.",
    )],
    ..oracle::SIEGE_ZOMBIE
};
