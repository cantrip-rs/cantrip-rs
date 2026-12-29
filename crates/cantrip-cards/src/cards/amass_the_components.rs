use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Draw three cards, then put a card from your hand on the bottom of your library." (CR 121.1): the controller draws three,
/// then chooses one card of the hand (none, when the hand is empty, CR 608.2d) to put on the bottom, the choice made as it resolves.
fn draw_three_then_put_one_on_the_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 3);
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOnBottom, hand, select::CARD)?;
    g.put_into_library(&chosen, LibraryPlace::Bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_three_then_put_one_on_the_bottom), ..oracle::AMASS_THE_COMPONENTS };
