use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "As this creature enters, remove all counters from all permanents. This creature enters with a +1/+1 counter on it for each
/// counter removed this way." (CR 614.1c, 614.12): every permanent on the battlefield, any player's, loses all its counters as
/// Thief of Blood would enter, and the total removed is the number of +1/+1 counters it enters with.
fn remove_all_counters_as_it_enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let permanents = g.state().battlefield().to_vec();
    let removed: i32 = permanents.iter().map(|&id| effects::remove_all_counters(g, id)).sum();
    entering.counters[CounterKind::PlusOne as usize] += removed;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(remove_all_counters_as_it_enters),
    ..oracle::THIEF_OF_BLOOD
};
