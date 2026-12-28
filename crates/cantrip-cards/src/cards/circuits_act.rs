use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Roll three six-sided dice. For each different result, create a 1/1 white Clown Robot artifact creature token." (CR 706.2): a result
/// two dice share counts once (the ruling of 2022-10-07), each read after every modifier.
fn a_robot_for_each_different_result(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut results: Vec<i32> = g.roll_dice(item.controller, 6, 3).iter().map(|roll| roll.result).collect();
    results.sort_unstable();
    results.dedup();
    tokens::create(g, item.controller, &tokens::CLOWN_ROBOT, results.len() as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], a_robot_for_each_different_result), ..oracle::CIRCUITS_ACT };

pub static EXTRA: &[&CardDef] = &[&tokens::CLOWN_ROBOT];
