use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target permanent to its owner's hand." (CR 608.2): nothing if the permanent is no longer a legal target as the
/// spell resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    // Split second (CR 702.61a): while it is on the stack, players can't cast spells or activate abilities that aren't mana
    // abilities; the core enforces it.
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[targets::PERMANENT], effects::return_first_target_to_hand),
    ..oracle::WIPE_AWAY
};
