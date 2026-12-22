use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap target artifact, creature, or land." (CR 701.26a): the target becomes tapped, if it is still a legal target
/// (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_CREATURE_OR_LAND], effects::tap_targets),
    // "Buyback {2}{U} (You may pay an additional {2}{U} as you cast this spell. If you do, put this card into your hand as it
    // resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand.
    kicker: kicker(mana("{2}{U}")),
    replacements: &[BUYBACK],
    ..oracle::MIND_GAMES
};
