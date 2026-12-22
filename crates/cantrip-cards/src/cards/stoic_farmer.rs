use cantrip_api::*;
use cantrip_mechanics::{an_opponent_controls_more_lands, foretell, library, select, triggers};
use cantrip_oracle as oracle;

/// "Search your library for a basic Plains card and reveal it. If an opponent controls more lands than you, put it onto the
/// battlefield tapped. Otherwise, put it into your hand. Then shuffle." (CR 701.23): the search finds a basic Plains (CR 205.4c)
/// or nothing (CR 701.23b). The lands are compared as the ability resolves (CR 608.2h), not as it triggers.
/// The card is revealed wherever it goes (CR 701.20a).
fn search_for_a_basic_plains_to_battlefield_or_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if an_opponent_controls_more_lands(g, &g.item_asker(item, you)) {
        let found = library::search(g, you, you, item.object, SearchDestination::BattlefieldTapped, select::BASIC_PLAINS_CARD)?;
        g.reveal(you, &found);
        g.put_all_onto_battlefield_as(&found.into_iter().map(|card| (card, you, true)).collect::<Vec<_>>())?;
        g.shuffle(you);
    } else {
        library::find_to_hand(g, you, item.object, select::BASIC_PLAINS_CARD, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        foretell::ABILITY,
        triggered(
            triggers::THIS_ENTERS,
            search_for_a_basic_plains_to_battlefield_or_hand,
            "When this creature enters, search your library for a basic Plains card and reveal it. If an opponent controls more lands than you, put it onto the battlefield tapped. Otherwise, put it into your hand. Then shuffle.",
        ),
    ],
    foretell: Some(mana("{1}{W}")),
    ..oracle::STOIC_FARMER
};
