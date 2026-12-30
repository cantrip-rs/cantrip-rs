use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// What it enters with, in the order offered (`labels`).
const COUNTERS: [CounterKind; 2] = [CounterKind::Deathtouch, CounterKind::Lifelink];

/// "This creature enters with your choice of a deathtouch counter or a lifelink counter on it" (CR 614.1c, 614.12a, 122.1b): chosen
/// by its controller as it enters, so it is asked even though only two kinds are offered.
fn enters_with_your_choice_of_counter(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let chosen = choose::one_of(g, entering.controller, entering.object, vec![Label::Card(card, 0), Label::Card(card, 1)])?;
    entering.counters[COUNTERS[chosen as usize] as usize] += 1;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["deathtouch counter", "lifelink counter"],
    enters: Some(enters_with_your_choice_of_counter),
    ..oracle::BOOT_NIPPER
};
