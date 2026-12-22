use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        effects::plus_one_counter_on_this,
        "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
    ),
        triggered(
            triggers::ANOTHER_CREATURE_DIES,
            effects::plus_one_counter_on_this,
            "Whenever another creature dies, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::HAVENGUL_VAMPIRE
};
