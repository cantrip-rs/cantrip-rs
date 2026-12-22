use cantrip_api::*;
use cantrip_mechanics::{choose, library, select};
use cantrip_oracle as oracle;

/// "Reveal a creature card in your hand" (CR 701.20): you choose one creature card from your hand and reveal it. With no creature
/// card in your hand nothing is revealed and no card has its name: the library is still searched, for nothing, and shuffled
/// (CR 101.3, 609.3).
/// "Search your library for a card with the same name as that card, reveal it, put it into your hand, then shuffle" (CR 701.23,
/// 201.2, 701.20, 701.24): the name is a stated quality, so the search may find none (CR 701.23b; the 2004 ruling says you do
/// not have to find a card). The library is shuffled whether or not a card is found.
fn reveal_and_search_for_same_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> = g.state().zone(Zone::hand(you)).iter().copied().filter(|&c| g.chars(c).is(CardType::Creature)).collect();
    let revealed = choose::select(g, you, item.object, Purpose::Reveal, creatures, select::creature_cards(select::exactly(1)))?;
    g.reveal(you, &revealed);
    let rule = match revealed.first() {
        Some(&card) => select::cards(select::up_to(1)).with(select::named(g.chars(card).card)),
        None => select::cards(select::up_to(0)),
    };
    library::find_to_hand(g, you, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}").and(TAP),
        reveal_and_search_for_same_name,
        "{4}, {T}: Reveal a creature card in your hand. Search your library for a card with the same name as that card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::ASSEMBLY_HALL
};
