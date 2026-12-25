use cantrip_api::*;
use cantrip_mechanics::{choose, library, lands_you_control, select, triggers};
use cantrip_oracle as oracle;

/// "Choose an opponent who controls more lands than you. Search your library for a number of Plains cards equal to the difference,
/// reveal those cards, put one of them onto the battlefield tapped and the rest into your hand, then shuffle" (CR 608.2d, 701.23): the
/// opponent is chosen as the ability resolves. If none controls more lands than you, the library is still searched and shuffled, for
/// no card (the ruling). Fewer cards than the difference may be found (CR 701.23b).
fn choose_an_opponent_and_search_for_plains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mine = lands_you_control(g, you);
    let with_more: Vec<PlayerId> = g.state().opponents(you).filter(|&p| lands_you_control(g, p) > mine).collect();
    let difference = match choose::player(g, you, item.object, with_more, "controls more lands than you", 0)? {
        Some(opponent) => lands_you_control(g, opponent) - mine,
        None => 0,
    };
    let rule = select::plains_cards(select::up_to(difference as u32));
    library::search_two_one_onto_battlefield_tapped_other_into_hand(g, item, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_LEAVES,
        choose_an_opponent_and_search_for_plains,
        "When this creature leaves the battlefield, choose an opponent who controls more lands than you. Search your library for a number of Plains cards equal to the difference, reveal those cards, put one of them onto the battlefield tapped and the rest into your hand, then shuffle.",
    )],
    ..oracle::BOREAS_CHARGER
};
