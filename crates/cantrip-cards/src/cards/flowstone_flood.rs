use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, kicker, targets};
use cantrip_oracle as oracle;

/// "Destroy target land." (CR 701.8a).
/// "Buyback—Pay 3 life, Discard a card at random. (You may pay 3 life and discard a card at random in addition to any other
/// costs as you cast this spell. If you do, put this card into your hand as it resolves.)" (CR 702.27a, 118.8): one non-mana
/// buyback cost of two parts, both paid with the other costs or neither.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effects::destroy_first_target),
    optional_cost: Some(kicker::non_mana(life(3).and(discard_cards_at_random(1)))),
    labels: &["Cast without buyback", "Buyback\u{2014}Pay 3 life, Discard a card at random"],
    replacements: &[BUYBACK],
    ..oracle::FLOWSTONE_FLOOD
};
