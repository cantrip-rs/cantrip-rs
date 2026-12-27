use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player discards a card" (CR 603.2, 701.9a): the damaged player
/// chooses the card. Morph {B} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{B}")), "Morph {B}")],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::that_player_discards_a_card,
        "Whenever this creature deals combat damage to a player, that player discards a card.",
    )],
    ..oracle::HEADHUNTER
};
