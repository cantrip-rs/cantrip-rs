use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_mechanics::select::{self, Selection};
use cantrip_oracle as oracle;

/// "Any number of permanent cards with different names" (CR 107.1c: none counts; CR 201.2b: no two share a name).
const PERMANENT_CARDS_WITH_DIFFERENT_NAMES: Selection =
    Selection::of(select::ANY_NUMBER, &[select::PERMANENT_CARD, select::DIFFERENT_NAMES]).called("permanent");

/// "Return any number of permanent cards with different names from your graveyard to the battlefield." The cards are chosen
/// as the spell resolves, not targeted (CR 608.2d, and the card's ruling), from among its controller's graveyard, and all
/// enter together, one event, under that player's control (CR 110.2a, 603.6a): an Aura chooses what it enchants as it
/// enters (CR 303.4f), never another card entering with it, and stays in the graveyard with nothing to enchant (CR 303.4g,
/// and the card's rulings).
fn return_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard = g.state().zone(Zone::graveyard(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, PERMANENT_CARDS_WITH_DIFFERENT_NAMES)?;
    let moves: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&moves)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_them), ..oracle::EERIE_ULTIMATUM };
