use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target Equipment an opponent controls" (CR 115.1, 301.5).
fn equipment_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::EQUIPMENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

/// "Gain control of target Equipment an opponent controls until end of turn. Attach it to this creature. When you lose control of
/// that Equipment, unattach it." (CR 613.1b, 701.3a, 603.7b): the control is gained even if this creature is gone or can't be
/// equipped by it (its ruling). The delayed ability then watches the Equipment with no end of its own, until you lose control of it
/// for any reason, whatever has become of this creature.
fn grab_the_gear(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(equipment) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, equipment, item.controller, Duration::EndOfTurn);
    g.end_sentence();
    g.attach(equipment, item.object);
    g.end_sentence();
    g.delayed_trigger(DelayedWhen::WhenEvent, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Object(equipment));
    Ok(())
}

/// "Unattach it" (CR 701.3d): the Equipment, from whatever creature it is attached to by now (its ruling).
fn unattach_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(equipment) = item.subject.object() {
        g.unattach(equipment);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grab_the_gear,
        "Whenever this creature attacks, gain control of target Equipment an opponent controls until end of turn. Attach it to this creature. When you lose control of that Equipment, unattach it.",
    )
    .targets(&[target(equipment_an_opponent_controls)])],
    delayed: &[triggered(triggers::YOU_LOSE_CONTROL_OF_THIS, unattach_it, "When you lose control of that Equipment, unattach it.")],
    ..oracle::OGRE_GEARGRABBER
};
