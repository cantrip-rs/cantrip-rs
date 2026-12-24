use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_oracle as oracle;

const MAY_REVEAL: Question = Question::new(
    "Reveal",
    "reveal the top card of your library?",
    "Each opponent loses life equal to that card's mana value",
    "Reveal it",
    "Don't reveal it",
);

/// "At the beginning of your end step, you may reveal the top card of your library. If you do, each opponent loses life equal to
/// that card's mana value" (CR 603.2, 701.20a, 119.3, 202.3). The revealing is the controller's choice (CR 608.2d), asked only
/// when there is a top card to reveal, so an empty library asks nothing. The mana value is read as the card is revealed, and the
/// card stays on top of the library.
fn reveal_top_each_opponent_loses_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = cantrip_mechanics::top_of_library(g, you, 1).first() else {
        return Ok(());
    };
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&MAY_REVEAL))? {
        return Ok(());
    }
    let mana_value = g.mana_value(top) as i32;
    g.reveal(you, &[top]);
    g.each_opponent_loses_life(you, mana_value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        reveal_top_each_opponent_loses_its_mana_value,
        "At the beginning of your end step, you may reveal the top card of your library. If you do, each opponent loses life equal to that card's mana value.",
    )],
    ..oracle::BANEFUL_OMEN
};
