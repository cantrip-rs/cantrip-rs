use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            effects::plus_one_counter_on_this,
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
        ability(cost("{3}{U}"), effects::this_cant_be_blocked_this_turn, "Cunning Action — {3}{U}: This creature can't be blocked this turn."),
    ],
    ..oracle::GUILD_THIEF
};
