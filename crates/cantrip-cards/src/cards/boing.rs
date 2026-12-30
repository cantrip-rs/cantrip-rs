use cantrip_api::*;
use cantrip_mechanics::{effects, scry, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand, then roll a six-sided die. If the result is 3 or less, scry a number of cards equal to
/// the result." (CR 400.3, 706.2, 701.22): the result is the roll with its modifiers, and a result of 0 or less scries nothing
/// (CR 107.1b, 701.22b).
fn return_it_then_roll_and_scry_the_result_if_3_or_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    let result = g.roll_die(item.controller, 6).result;
    if result <= 3 {
        scry(g, item.controller, item.object, result.max(0) as usize)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], return_it_then_roll_and_scry_the_result_if_3_or_less),
    ..oracle::BOING
};
