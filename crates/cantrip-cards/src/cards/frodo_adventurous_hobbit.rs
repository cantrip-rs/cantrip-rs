use cantrip_api::*;
use cantrip_mechanics::history::you_gained_three_or_more_life_this_turn;
use cantrip_mechanics::{effects, partner_with, the_ring, triggers};
use cantrip_oracle as oracle;

/// "The Ring tempts you. Then if Frodo is your Ring-bearer and the Ring has tempted you two or more times this game, draw a card."
/// (CR 701.54a, 701.54e): this temptation counts, and so does one from before Frodo came. A Frodo that has left the battlefield, or that
/// another player now controls, is not your Ring-bearer.
fn tempted_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    the_ring::the_ring_tempts_you(g, item)?;
    if g.ring_bearer(you) == Some(item.object) && the_ring::tempted_at_least(g, you, 2) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Sam, Loyal Attendant", "Partner with Sam, Loyal Attendant"),
        triggered(
            triggers::THIS_ATTACKS,
            tempted_then_draw,
            "Whenever Frodo attacks, if you gained 3 or more life this turn, the Ring tempts you. Then if Frodo is your Ring-bearer and the Ring has tempted you two or more times this game, draw a card.",
        )
        .condition(you_gained_three_or_more_life_this_turn),
    ],
    ..oracle::FRODO_ADVENTUROUS_HOBBIT
};
