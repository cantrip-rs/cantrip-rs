use cantrip_api::*;
use cantrip_mechanics::an_opponent_controls_more_lands;
use cantrip_oracle as oracle;

/// "You may look at the top card of your library any time" (CR 401.5).
/// "As long as an opponent controls more lands than you, you may play lands from the top of your library" (CR 305.1, 604.2):
/// the condition is asked each time a land could be played from the top, so it holds only while an opponent has more lands
/// than its controller (CR 109.5). First strike (CR 702.7) comes from the card's text.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::While(an_opponent_controls_more_lands, &[PlayRule::LibraryTopLands])],
    ..oracle::VERGE_RANGERS
};
