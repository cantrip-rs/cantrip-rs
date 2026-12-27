use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{self, SQUAD}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{2}")),
    abilities: &[
        SQUAD,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::draw_a_card,
            "Suppressing Fire — Whenever this creature deals combat damage to a player, draw a card.",
        ),
    ],
    ..oracle::VANGUARD_SUPPRESSOR
};
