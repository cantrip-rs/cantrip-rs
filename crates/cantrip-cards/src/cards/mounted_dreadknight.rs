use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "This creature enters with a +1/+1 counter on it if an opponent lost life this turn" (CR 614.1c, 119.3): judged as it enters, for the
/// player it enters under. An opponent who has since gained the life back still lost it (the ruling).
fn enters_with_a_counter_if_an_opponent_lost_life(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if history::an_opponent_lost_life_this_turn(g, entering.controller) {
        entering.counters[CounterKind::PlusOne as usize] += 1;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { enters: Some(enters_with_a_counter_if_an_opponent_lost_life), ..oracle::MOUNTED_DREADKNIGHT };
