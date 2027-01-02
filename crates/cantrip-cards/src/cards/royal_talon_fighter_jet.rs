use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "The number of +1/+1 counters on it" (CR 122.1): read as the trigger resolves, from this Vehicle as it is then (CR 608.2h); or
/// as it last was on the battlefield.
fn soldiers_for_its_plus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.obj(item.object).counters(CounterKind::PlusOne) as u32;
    tokens::create(g, item.controller, &tokens::SOLDIER, n)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This Vehicle enters with X +1/+1 counters on it" (CR 614.1c, 122.1, 107.3m).
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[
        triggered(THIS_ENTERS_OR_ATTACKS, soldiers_for_its_plus_one_counters, "Whenever this Vehicle enters or attacks, create a number of 1/1 white Soldier creature tokens equal to the number of +1/+1 counters on it."),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::ROYAL_TALON_FIGHTER_JET
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
