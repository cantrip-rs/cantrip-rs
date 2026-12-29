use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever enchanted creature becomes the target of a spell or ability" (CR 603.2, 303.4b): the subject is the spell, whose controller
/// is asked as this ability resolves, or for an ability the player who controls it, which nothing changes. `data[0]` is the creature,
/// "that creature" even if this Aura is on another one by then.
fn enchanted_creature_becomes_the_target(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(creature), by, controller, ability, .. } if q.obj(source).attached_to == Some(*creature) => {
            let subject = if *ability { Target::Player(*controller) } else { Target::Object(*by) };
            Some(Fired { subject, data: [creature.0, 0] })
        }
        _ => None,
    }
}

/// "That spell or ability's controller gains control of that creature. (This effect lasts indefinitely.)" (CR 608.2h, 611.2a, 613.1b): the
/// player who controls the spell now, or who last controlled it if it has left the stack.
fn its_controller_gains_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player().or_else(|| item.subject.object().map(|spell| g.controller(spell))) else { return Ok(()) };
    g.gain_control(item.object, ObjectId(item.data[0]), player, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, enchanted_creature_becomes_the_target),
        its_controller_gains_control,
        "Whenever enchanted creature becomes the target of a spell or ability, that spell or ability's controller gains control of that creature. (This effect lasts indefinitely.)",
    )],
    ..oracle::FRACTURED_LOYALTY
};
