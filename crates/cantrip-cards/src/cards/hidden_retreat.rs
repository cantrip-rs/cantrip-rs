use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Put a card from your hand on top of your library" is the whole cost, and the card is not shown (CR 118.3, 401.4). The effect is
/// about the target spell, and `granted_preventions` below, not the function's name, says that all its damage is prevented (CR
/// 615.1), combat damage or not.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        put_cards_from_hand_on_top_of_library(1),
        prevention::all_combat_damage_dealt_by_target_this_turn,
        "Put a card from your hand on top of your library: Prevent all damage that would be dealt by target instant or sorcery spell this turn.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_SPELL])],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all damage dealt by that spell",
        text: "Prevent all damage that would be dealt by target instant or sorcery spell this turn.",
        ..prevention::DAMAGE_DEALT_BY
    }],
    ..oracle::HIDDEN_RETREAT
};
