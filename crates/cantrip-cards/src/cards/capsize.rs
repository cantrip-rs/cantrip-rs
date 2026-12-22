use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target permanent to its owner's hand." (CR 400.7): the target goes to its owner's hand and is a new object.
/// "Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effects::return_first_target_to_hand),
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::CAPSIZE
};
