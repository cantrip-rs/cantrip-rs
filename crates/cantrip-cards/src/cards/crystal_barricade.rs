use cantrip_api::*;
use cantrip_mechanics::{prevention, statics};
use cantrip_oracle as oracle;

/// "Defender" is a core keyword. "You have hexproof" (CR 702.11c) is a player keyword ability of the permanent
/// (`statics::YOU_HAVE_HEXPROOF`).
pub static CARD: CardDef = CardDef {
    player_keywords: &[statics::YOU_HAVE_HEXPROOF],
    preventions: &[prevention::ALL_NONCOMBAT_DAMAGE_TO_YOUR_OTHER_CREATURES],
    ..oracle::CRYSTAL_BARRICADE
};
