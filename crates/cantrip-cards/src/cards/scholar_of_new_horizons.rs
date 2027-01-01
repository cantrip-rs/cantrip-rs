use cantrip_api::*;
use cantrip_mechanics::an_opponent_controls_more_lands;
use cantrip_mechanics::library::search;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "A Plains card" (CR 205.3i, 305.6): a land card with the subtype Plains, basic or not, read through this card's own words.
const PLAINS_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Plains)]).called("Plains");

/// Search your library for a Plains card and reveal it. If an opponent controls more lands than you, you may put that card
/// onto the battlefield tapped. If you don't put the card onto the battlefield, put it into your hand. Then shuffle.
/// (CR 701.23, 701.20a, 701.23b): the card found is revealed, and where it goes is decided after it is found (the Found
/// destination, as Transmute Artifact's search does). It goes to hand unless the controller may put it onto the battlefield
/// tapped (an opponent has more lands, and the player says yes) and it can enter; the search may find nothing.
fn search_plains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let found = search(g, player, player, item.object, SearchDestination::Found, PLAINS_CARD)?;
    if let Some(&card) = found.first() {
        g.reveal(player, &found);
        let asker = g.item_asker(item, player);
        let enter = an_opponent_controls_more_lands(g, &asker) && effects::ask_may_enter(g, player, item.object, &[(card, player)], Purpose::Optional)?;
        if enter {
            g.put_onto_battlefield(card, player, true)?;
        }
        // "If you don't put the card onto the battlefield": one that couldn't enter (Worms of the Earth) goes to the hand too. A
        // card that left the library is a new object, which this doesn't name (CR 400.7).
        g.return_to_hand_revealed(&[card]);
    }
    g.shuffle(player);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with a +1/+1 counter on it." (CR 614.1c, 122.6)
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(
        TAP.and(remove_counters_among(1, targets::filters::any)),
        search_plains,
        "{T}, Remove a counter from a permanent you control: Search your library for a Plains card and reveal it. If an opponent controls more lands than you, you may put that card onto the battlefield tapped. If you don't put the card onto the battlefield, put it into your hand. Then shuffle.",
    )],
    ..oracle::SCHOLAR_OF_NEW_HORIZONS
};
