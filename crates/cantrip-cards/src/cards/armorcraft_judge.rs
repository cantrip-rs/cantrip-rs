use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Draw a card for each creature you control with a +1/+1 counter on it" (CR 121.1, 608.2h): counted as this ability
/// resolves, the Judge itself among them if it has one.
fn draw_a_card_for_each_creature_you_control_with_a_plus_one_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = effects::creatures_you_control_with_plus_one_counters(g, item.controller).len();
    g.draw(item.controller, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        draw_a_card_for_each_creature_you_control_with_a_plus_one_counter,
        "When this creature enters, draw a card for each creature you control with a +1/+1 counter on it.",
    )],
    ..oracle::ARMORCRAFT_JUDGE
};
