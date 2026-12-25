use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::that_player_discards_a_card_at_random,
        "Hellbent \u{2014} Whenever this creature deals combat damage to a player, if you have no cards in hand, that player discards a card at random.",
    )
    .condition(you_have_no_cards_in_hand)],
    ..oracle::HEADLESS_SPECTER
};
