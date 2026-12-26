use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a basic land card?",
    "Reveal it, put it into your hand, then shuffle. You skip your draw step this turn",
    "Search",
    "Don't search",
);

/// "You may search your library for a basic land card ... If you do, you skip your draw step this turn" (CR 701.23b, 614.10): "if you do" is
/// about the search, found or not (the 2004-10-04 ruling). The draw step is skipped for the whole turn, an additional one too
/// (CR 500.8), and nothing of a later turn is.
fn may_search_and_skip_the_draw_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        library::find_to_hand(g, item.controller, item.object, select::BASIC_LAND_CARD, true)?;
        g.skip_every(item, item.controller, SkippedPart::DrawStep, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_search_and_skip_the_draw_step,
        "At the beginning of your upkeep, you may search your library for a basic land card, reveal that card, put it into your hand, then shuffle. If you do, you skip your draw step this turn.",
    )],
    ..oracle::ELFHAME_SANCTUARY
};
