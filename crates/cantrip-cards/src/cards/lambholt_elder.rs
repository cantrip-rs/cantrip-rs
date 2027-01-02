use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, werewolves};
use cantrip_oracle as oracle;

/// Silverpelt Werewolf: "Whenever this creature deals combat damage to a player, draw a card." (CR 510.2, 121.1) and the
/// return to the Elder after two spells by one player (CR 603.4).
pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            |g, item| effects::draw(g, item, 1),
            "Whenever this creature deals combat damage to a player, draw a card.",
        ),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::SILVERPELT_WEREWOLF
};

pub static CARD: CardDef =
    CardDef { abilities: &[werewolves::TRANSFORM_AFTER_NO_SPELLS], back: Some(&BACK), ..oracle::LAMBHOLT_ELDER };
