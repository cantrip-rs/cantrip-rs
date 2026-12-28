use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "A creature named Shadowborn Apostle" (CR 201.2a): a creature card, its name read from its characteristics as the cost is paid.
fn shadowborn_apostle(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && chars.is_named("Shadowborn Apostle")
}

const DEMON_CREATURE_CARD: Selection =
    Selection::of(select::up_to(1), &[select::CREATURE, select::subtype_card(Subtype::Demon)]).called("Demon creature");

/// "Search your library for a Demon creature card, put it onto the battlefield, then shuffle." (CR 701.23, 701.24): the card may
/// be left unfound (CR 701.23b), and the library is shuffled either way.
fn search_for_a_demon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, DEMON_CREATURE_CARD, false)?;
    Ok(())
}

/// "A deck can have any number of cards named Shadowborn Apostle" is a deck-construction rule (CR 100.2a), not an ability: it is in
/// no game and no line of code here.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(Cost::sacrifice(6, shadowborn_apostle)),
        search_for_a_demon,
        "{B}, Sacrifice six creatures named Shadowborn Apostle: Search your library for a Demon creature card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::SHADOWBORN_APOSTLE
};
