use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::you_get_energy::<2>,
            "Whenever this creature deals combat damage to a player, you get {E}{E} (two energy counters).",
        ),
        ability(Cost::pay_energy(2), effects::plus_one_counter_on_this, "Pay {E}{E}: Put a +1/+1 counter on this creature."),
    ],
    ..oracle::LONGTUSK_CUB
};
