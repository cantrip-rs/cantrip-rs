use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent loses life equal to the amount of life they lost this turn." (CR 119.3, 608.2h): every loss this turn,
/// damage and life paid included, not the net change, read as this resolves.
fn feed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let lost = g.history().life_lost(opponent) as i32;
    g.lose_life(opponent, lost);
    Ok(())
}

/// "You gain life equal to the amount of life you gained this turn." (CR 119.3, 608.2h)
fn friends(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let gained = g.history().life_gained(item.controller) as i32;
    g.gain_life(item.controller, gained);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(feed, "Feed \u{2014} Target opponent loses life equal to the amount of life they lost this turn.").targets(&[targets::OPPONENT]),
    mode(friends, "Friends \u{2014} You gain life equal to the amount of life you gained this turn."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::YOUR_END_STEP,
        &MODAL,
        "At the beginning of your end step, choose one \u{2014}\n\u{2022} Feed \u{2014} Target opponent loses life equal to the amount of life they lost this turn.\n\u{2022} Friends \u{2014} You gain life equal to the amount of life you gained this turn.",
    )],
    ..oracle::ASTARION_THE_DECADENT
};
