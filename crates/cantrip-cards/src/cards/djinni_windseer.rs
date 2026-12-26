use cantrip_api::*;
use cantrip_mechanics::{effects, roll_table::roll_d20_for_a_number, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Roll a d20. 1—9 | Scry 1. 10—19 | Scry 2. 20 | Scry 3" (CR 706.3, 701.22).
fn roll_and_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = roll_d20_for_a_number(g, item, [1, 2, 3]);
    effects::scry(g, item, count as usize)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        roll_and_scry,
        "When this creature enters, roll a d20. 1\u{2014}9 | Scry 1. 10\u{2014}19 | Scry 2. 20 | Scry 3.",
    )],
    ..oracle::DJINNI_WINDSEER
};
