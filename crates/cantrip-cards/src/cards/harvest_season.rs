use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to X basic land cards, where X is the number of tapped creatures you control, put those cards onto
/// the battlefield tapped, then shuffle." X is counted as the spell resolves (CR 608.2h), with the
/// creatures that are tapped then. With no tapped creature X is 0: nothing is found and the library is still shuffled
/// (CR 701.23b).
fn search_for_basic_lands_tapped_as_many_as_tapped_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = g.permanents_of(you).into_iter().filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Creature)).count() as u32;
    library::find_to_battlefield(g, you, item.object, select::basic_land_cards(select::up_to(x)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_for_basic_lands_tapped_as_many_as_tapped_creatures),
    ..oracle::HARVEST_SEASON
};
