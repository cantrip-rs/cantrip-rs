use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "When enchanted creature becomes the target of a spell or ability" (CR 603.2, 303.4b): about that creature, "that creature"
/// though the Aura is on another one by then.
fn enchanted_creature_becomes_the_target(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(creature), .. } if q.obj(source).attached_to == Some(*creature) => Fired::about(Target::Object(*creature)),
        _ => None,
    }
}

/// "Destroy that creature. It can't be regenerated." (CR 701.8a, 701.19c): one that has left is a new object (CR 400.7).
fn destroy_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && targets::permanent(g, creature)
    {
        g.destroy_no_regen(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<3, 3>, "Enchanted creature gets +3/+3.")],
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, enchanted_creature_becomes_the_target),
        destroy_that_creature,
        "When enchanted creature becomes the target of a spell or ability, destroy that creature. It can't be regenerated.",
    )],
    ..oracle::SPINAL_GRAFT
};
