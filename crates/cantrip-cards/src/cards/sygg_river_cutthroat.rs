use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::EACH_END_STEP};
use cantrip_oracle as oracle;

/// The intervening "if an opponent lost 3 or more life this turn" (CR 603.4, 119.3): one opponent's total loss of the whole
/// turn, whatever they gained since and whether Sygg was there for it; losses of two opponents are not added up. Checked as
/// the end step begins and again as the ability resolves.
fn an_opponent_lost_three_or_more_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents_ever(asker.controller).any(|opponent| q.history().life_lost(opponent) >= 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_END_STEP,
        effects::may_draw_a_card,
        "At the beginning of each end step, if an opponent lost 3 or more life this turn, you may draw a card.",
    )
    .condition(an_opponent_lost_three_or_more_life)],
    ..oracle::SYGG_RIVER_CUTTHROAT
};
