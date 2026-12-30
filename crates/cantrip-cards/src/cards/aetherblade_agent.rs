use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT};
use cantrip_oracle as oracle;

// "Whenever this creature deals combat damage to a player or battle, draw a card." (CR 510.2, 120.3)
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT,
        effects::draw_a_card,
        "Whenever this creature deals combat damage to a player or battle, draw a card.",
    )],
    ..oracle::GITAXIAN_MINDSTINGER
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{U/P}"), effects::transform_self, "{4}{U/P}: Transform this creature. Activate only as a sorcery.").sorcery_speed()],
    back: Some(&BACK),
    ..oracle::AETHERBLADE_AGENT
};
