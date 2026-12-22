use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact." (CR 701.8a): the artifact is put into its owner's graveyard, if it is still a legal target
/// (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target),
    // "Buyback {3} ..." (CR 702.27a): BUYBACK sends the card to its owner's hand when the buyback cost is paid.
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::SHATTERING_PULSE
};
