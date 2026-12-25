use cantrip_api::*;
use cantrip_mechanics::{select, targets};
use cantrip_oracle as oracle;

/// "Exchange control of two target creatures controlled by different players. If you control neither creature, draw three cards": read
/// once they have changed hands (CR 608.2c). With one of them an illegal target nothing is known of who controls it, so
/// neither sentence does anything (CR 608.2b).
fn exchange_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(first), Some(second)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    let you = item.controller;
    g.exchange_control(item.object, first, second);
    g.end_sentence();
    if g.controller(first) != you && g.controller(second) != you {
        g.draw(you, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2).together(select::CONTROLLED_BY_DIFFERENT_PLAYERS)], exchange_then_draw),
    ..oracle::MODIFY_MEMORY
};
