use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever an artifact, creature, or enchantment enters": about its controller, who chooses the target, and carrying the permanent itself.
fn artifact_creature_or_enchantment_enters(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && [CardType::Artifact, CardType::Creature, CardType::Enchantment].iter().any(|&t| q.chars(new).is(t)) =>
        {
            Some(Fired { subject: Target::Player(q.controller(new)), data: [new.0, u32::MAX] })
        }
        _ => None,
    }
}

/// "Target permanent another player controls that shares a card type with it": another than the player whose permanent entered, and any
/// type in common, a land too for an artifact land (the ruling).
fn anothers_permanent_sharing_a_card_type(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let (Target::Object(id), Target::Player(player)) = (t, q.event_subject()) else { return false };
    let entered = ObjectId(q.event_data()[0]);
    targets::permanent(q, id) && q.controller(id) != player && CardType::ALL.into_iter().any(|t| q.chars(entered).is(t) && q.chars(id).is(t))
}

/// "Exchange control of those permanents."
fn exchange_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    g.exchange_control(item.object, ObjectId(item.data[0]), target);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, artifact_creature_or_enchantment_enters),
        exchange_them,
        "Whenever an artifact, creature, or enchantment enters, its controller chooses target permanent another player controls that shares a card type with it. Exchange control of those permanents.",
    )
    .targets(&[target(anothers_permanent_sharing_a_card_type)])
    .subject_chooses_targets()],
    ..oracle::CONFUSION_IN_THE_RANKS
};
