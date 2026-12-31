use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// What it enters with, in the order offered (`labels`).
const COUNTERS: [CounterKind; 2] = [CounterKind::Trample, CounterKind::Menace];

/// "This creature enters with your choice of a trample counter or a menace counter on it" (CR 614.1c, 614.12a, 122.1b): chosen
/// by its controller as it enters.
fn enters_with_your_choice_of_counter(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let chosen = choose::one_of(g, entering.controller, entering.object, vec![Label::Card(card, 0), Label::Card(card, 1)])?;
    entering.counters[COUNTERS[chosen as usize] as usize] += 1;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["trample counter", "menace counter"],
    enters: Some(enters_with_your_choice_of_counter),
    ..oracle::FEROCIOUS_TIGORILLA
};
