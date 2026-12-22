use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Buyback {4} (You may pay an additional {4} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
/// "Searing Touch deals 1 damage to any target." (CR 120.3a): the damage goes to the target, if it is still legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<1>),
    kicker: kicker(mana("{4}")),
    replacements: &[BUYBACK],
    ..oracle::SEARING_TOUCH
};
