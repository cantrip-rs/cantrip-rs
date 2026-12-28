use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

const TWO_PLANESWALKERS: Selection =
    Selection::of(select::up_to(2), &[select::PLANESWALKER]).called("planeswalker");

fn search_two_planeswalkers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, TWO_PLANESWALKERS, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_two_planeswalkers),
    ..oracle::IGNITE_THE_BEACON
};
