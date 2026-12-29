use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more artifacts you control enter" (CR 603.2c, 603.6a): each artifact of the batch is one of the things the
/// ability is about, so that "that much damage" can count them.
fn artifacts_you_control_enter(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::artifact_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    Fired::about(Target::Object(*new))
}

/// "This creature deals that much damage to each opponent" (CR 120.3, 603.2c): as many as the artifacts that entered together.
fn that_much_damage_to_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let many = g.event_objects(item).len() as u32;
    effects::damage_each_opponent(g, item, many);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, artifacts_you_control_enter),
        that_much_damage_to_each_opponent,
        "Whenever one or more artifacts you control enter, this creature deals that much damage to each opponent.",
    )
    .once_per_batch()],
    ..oracle::INGENIOUS_ARTILLERIST
};
