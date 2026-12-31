use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Another green creature" (CR 109.2): a creature other than the ability's source that is green as it is on the battlefield.
fn another_green_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let green = q.words(asker.source).color(Color::Green);
    id != asker.source && q.chars(id).is(CardType::Creature) && q.chars(id).colors.has(green)
}

/// "A green creature card" (CR 205.2a, 105.2): the card is a creature and green, as the library holds it. Green is read through
/// the words of Magus's text (CR 612.2).
fn green_creature_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let green = q.words(choice.source).color(Color::Green);
    Verdict::each(choice, |card| q.chars(card).is(CardType::Creature) && q.chars(card).colors.has(green))
}

/// "A green creature card", as the search names it.
const GREEN_CREATURE: Part = select::part(&(green_creature_card as SelectFn), 0, "a green creature card");

/// "Search your library for a green creature card, put it onto the battlefield, then shuffle" (CR 701.23): the search may find
/// nothing (CR 701.23b).
fn search_green_creature_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::Selection::new(select::up_to(1)).with(GREEN_CREATURE), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}, {T}").and(SACRIFICE_THIS.along_with(sacrifice(1, another_green_creature))),
        search_green_creature_to_battlefield,
        "{G}, {T}, Sacrifice this creature and another green creature: Search your library for a green creature card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::MAGUS_OF_THE_ORDER
};
