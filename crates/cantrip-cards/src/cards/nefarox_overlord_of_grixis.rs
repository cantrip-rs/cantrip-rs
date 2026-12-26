use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        triggered(
            triggers::THIS_ATTACKS_ALONE,
            effects::defending_player_sacrifices_a_creature,
            "Whenever Nefarox attacks alone, defending player sacrifices a creature of their choice.",
        ),
    ],
    ..oracle::NEFAROX_OVERLORD_OF_GRIXIS
};
