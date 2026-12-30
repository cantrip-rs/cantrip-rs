use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "You have hexproof" (CR 702.11c): a player keyword ability of the permanent, as Leyline of Sanctity prints it. Flying is printed.
pub static CARD: CardDef = CardDef {
    player_keywords: &[statics::YOU_HAVE_HEXPROOF],
    ..oracle::SPIRIT_OF_THE_HEARTH
};
