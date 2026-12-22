use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{choose, day_night, select, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top two cards of your library. Put one of them into your graveyard." (CR 701.20e, 608.2d): one must go, and the
/// other was never moved, so it is still on top of the library (the card's ruling). A library of one card shows that card, and it is the
/// one put into the graveyard (CR 609.3).
fn look_and_bin_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let looked = top_of_library(g, item.controller, 2);
    g.look_at(item.controller, &looked);
    g.end_sentence();
    let rule = select::cards(select::as_many_as_can(1));
    let binned = choose::select(g, item.controller, item.object, Purpose::PutIntoGraveyard, looked, rule)?;
    g.put_into_graveyard(&binned);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        look_and_bin_one,
        "Whenever day becomes night or night becomes day, look at the top two cards of your library. Put one of them into your graveyard.",
    )],
    ..oracle::CELESTUS_SANCTIFIER
};
