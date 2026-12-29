use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

const WHERE: Question = Question::new("PutOnTop", "put them on top of your library?", "If you don't, they go on the bottom", "Top", "Bottom");

/// "Draw three cards, then put two cards from your hand both on top of your library or both on the bottom of your library."
/// (CR 121.1, 401.4, 608.2d): the end is chosen as it resolves, then the cards, as many as the hand holds up to two, in the
/// order their owner chooses; with no card in hand nothing is asked.
fn cache(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 3);
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    if hand.is_empty() {
        return Ok(());
    }
    if effects::ask_may(g, you, item.object, Purpose::Ask(&WHERE))? {
        return effects::put_cards_from_hand_on_top(g, you, item.object, 2);
    }
    let rule = select::cards(select::as_many_as_can(2));
    let chosen = choose::select(g, you, item.object, Purpose::PutOnBottom, hand, rule)?;
    g.put_into_library(&chosen, LibraryPlace::Bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], cache), ..oracle::DREAM_CACHE };
