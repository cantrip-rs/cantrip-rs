use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{kicker, library};
use cantrip_oracle as oracle;

/// "Search your library for a card, put that card into your hand, then shuffle." (CR 701.23d, 701.24a) is the effect
/// Demonic Tutor uses.
/// "Buyback—Discard two cards. (You may discard two cards in addition to any other costs as you cast this spell. If you do,
/// put this card into your hand as it resolves.)" (CR 702.27a, 118.8): a non-mana buyback cost, paid with the other costs.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::search_for_a_card_to_hand),
    optional_cost: Some(kicker::non_mana(discard_cards(2))),
    labels: &["Cast without buyback", "Buyback\u{2014}Discard two cards"],
    replacements: &[BUYBACK],
    ..oracle::DEMONIC_COLLUSION
};
