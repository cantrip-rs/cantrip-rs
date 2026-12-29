use cantrip_api::*;
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

/// "As this creature enters, roll X d6. It enters with a number of +1/+1 counters on it equal to the total of those results"
/// (CR 614.12, 706.1, 706.2): one roll of X dice, each result read after its modifiers. X is what it was cast with (CR 107.3m),
/// 0 if it was not cast, and no die is rolled then.
fn roll_and_enter_with_the_total(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let total: i32 = g.roll_dice(entering.controller, 6, entering.x).iter().map(|roll| roll.result).sum();
    entering.counters[CounterKind::PlusOne as usize] += total.max(0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(roll_and_enter_with_the_total),
    abilities: &[ward::<4>("Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)")],
    ..oracle::NEVERWINTER_HYDRA
};
