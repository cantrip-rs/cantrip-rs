use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it, where X is the amount of life you've gained this turn" (CR 614.1c, 122.1,
/// 119.3): the life its controller gained this turn, read from the history as it enters.
fn enters_with_a_counter_per_life_gained_this_turn(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::PlusOne as usize] += g.history().life_gained(entering.controller) as i32;
    Ok(())
}

pub static CARD: CardDef = CardDef { enters: Some(enters_with_a_counter_per_life_gained_this_turn), ..oracle::VORACIOUS_WURM };
