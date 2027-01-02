use cantrip_api::*;
use cantrip_mechanics::{double, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, double the number of +1/+1 counters on it" (CR 701.10e, 603.2): the count is read as the
/// trigger resolves, and all the counters go on at once.
fn double_its_plus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    double::counters(g, &[item.object], CounterKind::PlusOne);
    Ok(())
}

/// "When this creature dies, create a number of 1/1 colorless Robot artifact creature tokens equal to the number of +1/+1
/// counters on this creature" (CR 603.10a, 608.2h): the count is the +1/+1 counters it had as it last was on the battlefield,
/// and no token is made when it had none.
fn create_a_robot_for_each_plus_one_counter_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.obj(item.object).counters(CounterKind::PlusOne);
    if n > 0 {
        tokens::create(g, item.controller, &tokens::ROBOT_1_1, n as u32)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::PlusOne as usize }, 2>),
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            double_its_plus_one_counters,
            "Whenever this creature attacks, double the number of +1/+1 counters on it.",
        ),
        triggered(
            triggers::THIS_DIES,
            create_a_robot_for_each_plus_one_counter_on_this,
            "When this creature dies, create a number of 1/1 colorless Robot artifact creature tokens equal to the number of +1/+1 counters on this creature.",
        ),
    ],
    ..oracle::BIG_MOTHER_MOUSER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROBOT_1_1];
