use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Aura enters attached to a creature": about that creature, which it is even if the Aura is moved before this resolves (the
/// ruling). An Aura that entered attached to nothing, or to something that isn't a creature, triggers nothing.
fn enters_attached_to_a_creature(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, source, event)?;
    let host = q.attached_to(source).filter(|&host| q.chars(host).is(CardType::Creature))?;
    Fired::about(Target::Object(host))
}

/// "Each other nontoken creature you control becomes a copy of that creature" (CR 707.2, 707.4, 611.2c): the ones there as this resolves,
/// with no duration, so they stay copies whatever happens to the Aura (the ruling). The creature is as it is then, or as it last was (CR
/// 608.2h).
fn others_become_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(host) = item.subject else { return Ok(()) };
    let mut others = g.permanents_of(item.controller);
    others.retain(|&id| id != host && !g.obj(id).token && g.chars(id).is(CardType::Creature));
    let values = g.copiable_values(host);
    copy::become_copies(g, item.object, &others, values, values, Duration::Indefinite);
    Ok(())
}

/// "Nontoken creatures you control enter as a copy of enchanted creature" (CR 614.1c, 616.1c, 707.2): not a choice, and only while it
/// enchants a creature, whoever controls that one. A creature entering is one that would be a creature on the battlefield under your
/// control (CR 614.12).
fn nontoken_creature_you_control(q: &dyn Query, me: &Asker, entering: &Entering) -> Option<ObjectId> {
    let applies = entering.controller == me.controller && !q.obj(entering.object).token && q.chars(entering.object).is(CardType::Creature);
    q.attached_to(me.source).filter(|&host| applies && q.chars(host).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, enters_attached_to_a_creature),
        others_become_copies,
        "When this Aura enters attached to a creature, each other nontoken creature you control becomes a copy of that creature.",
    )],
    enter_as_copy_rules: &[nontoken_creature_you_control],
    ..oracle::INFINITE_REFLECTION
};
