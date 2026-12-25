use cantrip_api::*;
use cantrip_mechanics::{effects, rampage, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
            |g, item| effects::draw(g, item, 1),
            "Whenever this creature becomes blocked, draw a card.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            effects::plus_one_counter_on_this,
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    ],
    ..oracle::SLITH_STRIDER
};
