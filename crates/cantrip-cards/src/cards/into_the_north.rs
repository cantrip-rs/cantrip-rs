use cantrip_api::*;
use cantrip_mechanics::{library, snow};
use cantrip_oracle as oracle;

/// "Search your library for a snow land card, put it onto the battlefield tapped, then shuffle." (CR 701.23, 205.4g, 305.4): one
/// card, which may be left unfound (CR 701.23b); the library is shuffled either way. The land comes in tapped, under your control,
/// which is not playing it (CR 305.4).
fn search_for_a_snow_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, snow::SNOW_LAND_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_for_a_snow_land), ..oracle::INTO_THE_NORTH };
