use cantrip_api::*;
use cantrip_mechanics::{roll_table::roll_d20_for_a_number, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, roll a d20." 1—9 you gain 1 life, 10—19 you gain 2 life, 20 you gain 5 life.
fn roll_for_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let life = roll_d20_for_a_number(g, item, [1, 2, 5]);
    g.gain_life(item.controller, life as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, roll_for_life, "Whenever this creature attacks, roll a d20. 1\u{2014}9 | You gain 1 life. 10\u{2014}19 | You gain 2 life. 20 | You gain 5 life.")],
    ..oracle::SYLVAN_SHEPHERD
};
