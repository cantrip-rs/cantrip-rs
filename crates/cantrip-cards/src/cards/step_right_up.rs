use cantrip_api::*;
use cantrip_mechanics::attractions;
use cantrip_oracle as oracle;

/// "Open two Attractions" (CR 701.51b): one after the other, as many as the Attraction deck has.
fn open_two_attractions(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attractions::open_an_attraction(g, item)?;
    attractions::open_an_attraction(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], open_two_attractions), ..oracle::STEP_RIGHT_UP };
