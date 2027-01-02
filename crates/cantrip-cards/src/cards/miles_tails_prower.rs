use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Draw a card if it has flying. Otherwise, put a flying counter on it." (CR 608.2c, 608.2h, 122.1b): the Vehicle that entered,
/// judged as the ability resolves, or as it last was if it has left; a counter only on one still on the battlefield (CR 400.7).
fn draw_or_flying_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(vehicle) = item.subject.object() else { return Ok(()) };
    if g.chars(vehicle).keywords.has(Keyword::Flying) {
        effects::draw(g, item, 1)
    } else {
        if g.is_on_battlefield(vehicle) {
            g.add_counters(vehicle, CounterKind::Flying, 1);
        }
        Ok(())
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::VEHICLE_YOU_CONTROL_ENTERS,
        draw_or_flying_counter,
        "Whenever a Vehicle you control enters, draw a card if it has flying. Otherwise, put a flying counter on it.",
    )],
    ..oracle::MILES_TAILS_PROWER
};
