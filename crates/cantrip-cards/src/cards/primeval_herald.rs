use cantrip_api::*;
use cantrip_mechanics::lands::may_fetch_basic;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever this creature enters or attacks, you may search your library for a basic land card, put it onto the
/// battlefield tapped, then shuffle" (CR 701.23): declining skips the search and the shuffle.
fn fetch_a_basic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_fetch_basic(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_ATTACKS,
        fetch_a_basic,
        "Whenever this creature enters or attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::PRIMEVAL_HERALD
};
