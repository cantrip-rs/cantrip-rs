use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Whether `player` has activated an ability this turn that targeted a creature they controlled as it was activated, whatever has
/// become of the creature since: the targets recorded before the activation under its stack item. Those recorded after it were
/// given to the ability on the stack (CR 115.7), and an activation taken back is in no history (CR 734.1).
fn has_activated_one(q: &dyn Query, player: PlayerId) -> bool {
    let activated = q.history().this_turn();
    activated.iter().enumerate().any(|(at, r)| match r.event {
        Event::AbilityActivated { player: by, serial, .. } if by == player && serial != 0 => activated[..at].iter().any(|t| {
            matches!(t.event, Event::BecameTarget { serial: of, types, whose, .. } if of == serial && whose == Some(player) && types.has(CardType::Creature))
        }),
        _ => false,
    })
}

/// "The first activated ability you activate during your turn that targets a creature you control costs {2} less to activate" (CR
/// 601.2f, 602.2b, 118.7a): whatever else it targets, and the first of the turn whether or not this was on the battlefield then.
fn first_that_targets_your_creature(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let you = q.controller(source);
    let yours = |t: &Target| matches!(*t, Target::Object(id) if q.is_on_battlefield(id) && q.controller(id) == you && q.chars(id).is(CardType::Creature));
    if matches!(costed, Costed::Ability(..) | Costed::PlayerAbility(..))
        && player == you
        && q.state().turn.active == you
        && targets.iter().any(yours)
        && !has_activated_one(q, you)
    {
        CostDelta::less(2)
    } else {
        CostDelta::NONE
    }
}

/// "Whenever one or more creatures you control become the target of an activated ability" (CR 115.10, 603.2): anyone's, a copy of
/// one too (CR 707.10). Each creature is an event of its own, and "this ability triggers only once each turn" keeps the first.
fn your_creature_becomes_the_target(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::BecameTarget { ability: true, serial, types, whose, .. }
            if whose == Some(me.controller)
                && types.has(CardType::Creature)
                && q.state().stack.iter().any(|i| i.serial == serial && i.kind == StackKind::Activated) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[first_that_targets_your_creature],
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, your_creature_becomes_the_target),
        |g, item| effects::draw(g, item, 1),
        "Whenever one or more creatures you control become the target of an activated ability, draw a card. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::PROFESSOR_HOJO
};
