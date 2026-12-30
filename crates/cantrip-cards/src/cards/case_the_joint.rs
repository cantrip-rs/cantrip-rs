use cantrip_api::*;
use cantrip_mechanics::{effects, top_of_library};
use cantrip_oracle as oracle;

/// "Draw two cards, then look at the top card of each player's library." (CR 121.1, 608.2c): the look comes after the draw, so the
/// controller sees the third card of their own library. Players are taken in turn order; an empty library shows nothing.
fn draw_two_then_look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    g.end_sentence();
    let tops: Vec<ObjectId> = g.state().apnap().flat_map(|p| top_of_library(g, p, 1)).collect();
    g.look_at(item.controller, &tops);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_two_then_look), ..oracle::CASE_THE_JOINT };
