use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it, where X is the total number of cards in all players' hands" (CR 614.1c,
/// 402.1, 122.1): every hand of a player still in the game, counted as this creature enters.
fn enters_with_a_counter_for_each_card_in_hands(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().seats().filter(|&p| g.state().in_game(p)).collect();
    let cards: usize = players.into_iter().map(|p| g.hand_of(p).len()).sum();
    entering.counters[CounterKind::PlusOne as usize] += cards as i32;
    Ok(())
}

/// Search your library for a land card, reveal it, put it into your hand, then shuffle (CR 701.23, 701.20a, 701.24).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::LAND_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_for_each_card_in_hands),
    abilities: &[ability(
        cost("{2}{G}").and(remove_counters(CounterKind::PlusOne, 1)),
        search,
        "{2}{G}, Remove a +1/+1 counter from this creature: Search your library for a land card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::REALM_SEEKERS
};
