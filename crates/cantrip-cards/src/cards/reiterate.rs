use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Copy target instant or sorcery spell. You may choose new targets for the copy." (CR 707.10): the copy is made from the
/// spell targeted, and its controller may choose new targets for it.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], copy::copy_target_spell),
    // "Buyback {3} ..." (CR 702.27a): BUYBACK sends the card to its owner's hand when the buyback cost is paid.
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::REITERATE
};
