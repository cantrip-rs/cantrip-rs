use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature becomes tapped" (CR 603.2, 701.26a): any player's creature, one trigger for each. A creature that
/// enters tapped never becomes tapped (CR 603.2e).
fn a_creature_becomes_tapped(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Tapped { permanent, .. } if q.chars(*permanent).is(CardType::Creature) => Fired::about(Target::Object(*permanent)),
        _ => None,
    }
}

/// "Destroy all tapped creatures. Until your next turn, whenever a creature becomes tapped, destroy it." (CR 701.8a, 603.7b,
/// 611.2b): the tapped creatures are destroyed together, then the delayed ability begins.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.obj(id).tapped)
        .collect();
    g.destroy_all(&tapped);
    g.end_sentence();
    g.delayed_trigger(DelayedWhen::UntilNextTurnOf(item.controller), item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], resolve),
    delayed: &[triggered(
        when_asked(EventMask::TAPPED, a_creature_becomes_tapped),
        effects::destroy_subject,
        "Whenever a creature becomes tapped, destroy it.",
    )],
    ..oracle::DONT_MOVE
};
