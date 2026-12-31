use cantrip_api::*;
use cantrip_mechanics::{commander, effects, targets};
use cantrip_oracle as oracle;

/// "Another target nonland permanent you control" (CR 115.1, 115.3): not one already chosen for this mode.
fn another_nonland_permanent_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::nonland_permanent_you_control_filter(q, asker, t) && !q.chosen_targets().contains(&t)
}

/// "Move all counters from target nonland permanent you control onto another target nonland permanent you control" (CR 122.5): every
/// kind, each keeping its number. With either target illegal by now nothing moves (CR 608.2b).
fn move_all_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(from), Some(onto)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    g.move_all_counters(from, onto);
    Ok(())
}

/// "Remove all counters from target nonland permanent you control. Draw a card for each counter removed this way" (CR 122.1, 608.2c): of
/// every kind, and only those that came off are counted.
fn remove_all_counters_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let removed = effects::remove_all_counters(g, permanent);
    g.end_sentence();
    effects::draw(g, item, removed.max(0) as u32)
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead." (CR 700.2, 903.3d): each mode has its own
/// targets, and both happen in the order printed.
static MODAL: ModalDef = modes(&[
    mode(move_all_counters, "Move all counters from target nonland permanent you control onto another target nonland permanent you control.")
        .targets(&[targets::NONLAND_PERMANENT_YOU_CONTROL, target(another_nonland_permanent_you_control)]),
    mode(remove_all_counters_and_draw, "Remove all counters from target nonland permanent you control. Draw a card for each counter removed this way.")
        .targets(&[targets::NONLAND_PERMANENT_YOU_CONTROL]),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::NEXUS_MENTALITY };
