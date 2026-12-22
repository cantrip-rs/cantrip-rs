use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, kicker, targets};
use cantrip_oracle as oracle;

/// "Counter target spell." (CR 701.6a).
/// "Buyback—Discard two cards. (You may discard two cards in addition to any other costs as you cast this spell. If you do,
/// put this card into your hand as it resolves.)" (CR 702.27a, 118.8): a non-mana buyback cost, paid with the other costs.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    optional_cost: Some(kicker::non_mana(discard_cards(2))),
    labels: &["Cast without buyback", "Buyback\u{2014}Discard two cards"],
    replacements: &[BUYBACK],
    ..oracle::FORBID
};
