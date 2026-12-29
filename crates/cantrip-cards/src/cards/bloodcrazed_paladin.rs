use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "This creature enters with a +1/+1 counter on it for each creature that died this turn" (CR 614.1c, 122.1, 700.4): the number of
/// creatures put into a graveyard from the battlefield this turn, read from the history as it enters.
fn enters_with_a_counter_for_each_creature_that_died(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::PlusOne as usize] += history::creatures_died_this_turn(g, None) as i32;
    Ok(())
}

pub static CARD: CardDef = CardDef { enters: Some(enters_with_a_counter_for_each_creature_that_died), ..oracle::BLOODCRAZED_PALADIN };
