use cantrip_api::*;
use cantrip_mechanics::exchange;
use cantrip_oracle as oracle;

/// "Exchange your graveyard and library. Then shuffle your library." (CR 701.12d, 701.12f): the cards of the two zones trade places
/// (with either empty, the other's cards still move), and then the library, now holding the old graveyard, is shuffled.
fn exchange_graveyard_and_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    exchange::zones(g, you, ZoneKind::Graveyard, ZoneKind::Library);
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exchange_graveyard_and_library), ..oracle::MORALITY_SHIFT };
