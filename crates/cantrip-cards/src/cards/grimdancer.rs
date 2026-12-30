use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// What it can enter with, in the order offered (`labels`).
const COUNTERS: [CounterKind; 3] = [CounterKind::Menace, CounterKind::Deathtouch, CounterKind::Lifelink];

/// "This creature enters with your choice of two different counters on it from among menace, deathtouch, and lifelink" (CR 614.1c,
/// 614.12a, 122.1b): its controller chooses the first kind, then a second kind from the two left, so the two are different. Each
/// choice is asked even when only one could matter.
fn enters_with_your_choice_of_two_different_counters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let first = choose::one_of(
        g,
        entering.controller,
        entering.object,
        (0..COUNTERS.len() as u8).map(|i| Label::Card(card, i)).collect(),
    )? as usize;
    entering.counters[COUNTERS[first] as usize] += 1;
    let rest: Vec<usize> = (0..COUNTERS.len()).filter(|&i| i != first).collect();
    let second = choose::one_of(
        g,
        entering.controller,
        entering.object,
        rest.iter().map(|&i| Label::Card(card, i as u8)).collect(),
    )? as usize;
    entering.counters[COUNTERS[rest[second]] as usize] += 1;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["menace counter", "deathtouch counter", "lifelink counter"],
    enters: Some(enters_with_your_choice_of_two_different_counters),
    ..oracle::GRIMDANCER
};
