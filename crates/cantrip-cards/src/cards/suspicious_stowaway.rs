use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// The nightbound face. "This creature can't be blocked" (CR 509.1b) and daybound/nightbound come from the card's JSON keywords.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature deals combat damage to a player, draw a card.",
    )],
    ..oracle::SEAFARING_WEREWOLF
};

/// The daybound face. "This creature can't be blocked" (CR 509.1b) and daybound/nightbound come from the card's JSON keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::draw_then_discard::<1, 1>,
        "Whenever this creature deals combat damage to a player, draw a card, then discard a card.",
    )],
    back: Some(&BACK),
    ..oracle::SUSPICIOUS_STOWAWAY
};
