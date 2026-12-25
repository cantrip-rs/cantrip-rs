use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "if you didn't play a land this turn" (CR 603.4): asked as the end step begins and again as the ability resolves. A land an
/// effect put onto the battlefield was not played (CR 305.4), and one played before this artifact entered was.
fn you_did_not_play_a_land_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().select(EventQuery::kind(EventMask::LAND_PLAYED).this_turn().player(asker.controller)).next().is_none()
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::may_draw_a_card,
        "At the beginning of your end step, if you didn't play a land this turn, you may draw a card.",
    )
    .condition(you_did_not_play_a_land_this_turn)],
    ..oracle::MERCADIAN_ATLAS
};
