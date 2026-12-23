use cantrip_api::*;
use cantrip_mechanics::replacements::GAIN_THAT_MUCH_LIFE_PLUS_ONE;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Activate only if you have 111 or more life" (CR 602.5b): the controller's life total, read when the ability is asked.
fn you_have_111_or_more_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life >= 111
}

/// "Search your library for any number of creature cards, put them onto the battlefield, then shuffle." (CR 701.23, 701.24):
/// the search takes as many creature cards as the controller names, zero included, and puts them onto the battlefield untapped.
fn search_for_any_number_of_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::creature_cards(select::ANY_NUMBER), false)?;
    Ok(())
}

/// "If you would gain life, you gain that much life plus 1 instead." (CR 614.1a) is the shared replacement; the ability below
/// is "{2}{W}{B}{G}, {T}, Exile Bilbo: ...", paid with the exile of this creature (CR 118.8, 602.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}{B}{G}, {T}").and(EXILE_THIS),
        search_for_any_number_of_creatures,
        "{2}{W}{B}{G}, {T}, Exile Bilbo: Search your library for any number of creature cards, put them onto the battlefield, then shuffle. Activate only if you have 111 or more life.",
    )
    .condition(you_have_111_or_more_life)],
    replacements: &[GAIN_THAT_MUCH_LIFE_PLUS_ONE],
    ..oracle::BILBO_BIRTHDAY_CELEBRANT
};
