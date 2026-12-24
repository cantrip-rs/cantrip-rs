use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, search your library for any number of creature cards with total mana value 6 or less, put them
/// onto the battlefield, then shuffle" (CR 701.23): the choice is judged as a whole against 6, and the cards chosen enter
/// together.
fn search_creatures_with_total_mana_value_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::creature_cards(select::ANY_NUMBER).with(select::total_mana_value_at_most(6)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        search_creatures_with_total_mana_value_six,
        "When this creature dies, search your library for any number of creature cards with total mana value 6 or less, put them onto the battlefield, then shuffle.",
    )],
    ..oracle::PROTEAN_HULK
};
