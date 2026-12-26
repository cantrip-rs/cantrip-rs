use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever another permanent you control becomes the target of a spell or ability an opponent controls" (CR 115.1, 603.2c): any
/// permanent, not only a creature, but this enchantment itself; it is the event's subject. Each permanent that becomes a target is
/// its own event, so a spell with two of them as targets triggers this twice.
fn another_permanent_you_control_targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, .. }
            if *t != me.source
                && q.state().opponents(me.controller).any(|p| p == *controller)
                && q.is_on_battlefield(*t)
                && q.controller(*t) == me.controller =>
        {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, another_permanent_you_control_targeted_by_an_opponent),
        effects::may_return_subject_to_hand,
        "Whenever another permanent you control becomes the target of a spell or ability an opponent controls, you may return that permanent to its owner's hand.",
    )],
    ..oracle::CLOUD_COVER
};
