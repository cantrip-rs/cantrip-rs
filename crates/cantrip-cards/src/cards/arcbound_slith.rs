use cantrip_api::*;
use cantrip_mechanics::{effects, modular, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<1>),
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            effects::plus_one_counter_on_this,
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
        modular::TRIGGER,
    ],
    ..oracle::ARCBOUND_SLITH
};
