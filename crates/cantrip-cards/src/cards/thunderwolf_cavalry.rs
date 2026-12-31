use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        effects::plus_one_counter_on_each_other_creature_you_control,
        "Crushing Teeth \u{2014} Whenever this creature deals combat damage to a player, put a +1/+1 counter on each other creature you control.",
    )],
    ..oracle::THUNDERWOLF_CAVALRY
};
