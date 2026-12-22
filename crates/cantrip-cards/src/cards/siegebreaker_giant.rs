use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)",
    ],
    abilities: &[
        ability(cost("{3}{R}"), effects::first_target_cant_block_this_turn, "{3}{R}: Target creature can't block this turn.")
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SIEGEBREAKER_GIANT
};
