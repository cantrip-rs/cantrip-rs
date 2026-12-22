use cantrip_api::*;
use cantrip_mechanics::select::{basic_land_cards, up_to};
use cantrip_mechanics::{lands_you_control, library};
use cantrip_oracle as oracle;

/// "{T}, Exile this artifact: Search your library for up to X basic land cards, where X is the number of players who control
/// at least two more lands than you. Put those cards onto the battlefield, then shuffle" (CR 701.23, 608.2h): the number of
/// players is information from the game, counted once as the ability resolves (a 2013 ruling). The controller can never
/// have two more lands than themselves, so only the opponents still in the game are counted. The search still happens, and
/// the library is still shuffled, when X is 0 (the search is made even when it finds nothing).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mine = lands_you_control(g, you);
    let x = g.state().opponents(you).filter(|&player| lands_you_control(g, player) >= mine + 2).count() as u32;
    library::find_to_battlefield(g, you, item.object, basic_land_cards(up_to(x)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(EXILE_THIS), search, "{T}, Exile this artifact: Search your library for up to X basic land cards, where X is the number of players who control at least two more lands than you. Put those cards onto the battlefield, then shuffle.")],
    ..oracle::SURVEYORS_SCOPE
};
