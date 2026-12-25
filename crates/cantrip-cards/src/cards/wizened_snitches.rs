use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Players play with the top card of their libraries revealed" (CR 401.5): every player's top card is shown to all; it grants no
/// permission to play it. Flying comes from the content JSON (CR 702.9).
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::PlayersRevealLibraryTop],
    ..oracle::WIZENED_SNITCHES
};
