use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put target nonland permanent on top of its owner's library." Miracle {U} (CR 702.94a) is the core's: the first card
/// drawn in a turn may be cast for it. The target's owner is the player who draws it again (CR 400.7).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::put_first_target_on_top_of_library),
    miracle: Some(mana("{U}")),
    ..oracle::VANISHMENT
};
