use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls becomes the target of a spell or ability you control" (CR 603.2): the event's
/// controller is the one who controls the spell or ability, and the creature is the trigger's subject, taken while it is still
/// on the battlefield under an opponent of this creature's controller.
fn opponents_creature_targeted_by_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, .. }
            if *controller == me.controller
                && q.state().opponents(me.controller).any(|p| p == q.controller(*t))
                && q.is_on_battlefield(*t)
                && q.chars(*t).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

/// "Gain control of that creature for as long as you control this creature" (CR 613.1b, 611.2a): the creature is the trigger's
/// subject, and the control lasts while this creature stays under its controller's control (CR 611.2b).
fn gain_control_while_you_control_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::WhileSourceControlled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, opponents_creature_targeted_by_you),
        gain_control_while_you_control_this,
        "Whenever a creature an opponent controls becomes the target of a spell or ability you control, gain control of that creature for as long as you control this creature.",
    )],
    ..oracle::WILLBREAKER
};
