use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, effects};
use cantrip_oracle as oracle;

const DISCARD_TWO: Question = Question::new("Discard", "discard two cards?", "If you do, draw three cards", "Discard two", "Don't discard");

/// "You gain 2 life. Then you may discard two cards. If you do, draw three cards" (CR 608.2c, 608.2d, 701.9): the life is gained
/// first. Both cards are chosen as the spell resolves, or none; nothing is asked of a hand with fewer than two, whose size
/// every player knows, and the draw follows the choice to discard (CR 118.12).
fn gain_then_discard_two_to_draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::gain_life(g, item, 2)?;
    if g.state().zone(Zone::hand(you)).len() < 2 || !effects::ask_may(g, you, item.object, Purpose::Ask(&DISCARD_TWO))? {
        return Ok(());
    }
    let chosen = choose_from_hand(g, you, item.object, 2)?;
    g.discard_together(&chosen);
    g.draw(you, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_then_discard_two_to_draw_three),
    ..oracle::THRILLING_DISCOVERY
};
