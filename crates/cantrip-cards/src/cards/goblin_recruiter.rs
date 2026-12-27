use cantrip_api::*;
use cantrip_mechanics::library::find_to_top;
use cantrip_mechanics::select;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

const GOBLIN_CARDS: select::Selection = select::Selection::of(select::ANY_NUMBER, &[select::subtype_card(Subtype::Goblin)]).called("Goblin");

/// "Search your library for any number of Goblin cards, reveal them, then shuffle and put those cards on top in any order"
/// (CR 701.23, 701.20a, 701.24b). Any number, none included, and the library is shuffled whatever was found. A Goblin card is any
/// card with the subtype Goblin, creature or not, the type read through this card's words (CR 612.2).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_top(g, item.controller, item.object, GOBLIN_CARDS, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, search, "When this creature enters, search your library for any number of Goblin cards, reveal them, then shuffle and put those cards on top in any order.")],
    ..oracle::GOBLIN_RECRUITER
};
