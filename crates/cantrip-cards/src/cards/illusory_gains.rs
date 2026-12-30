use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls enters" (CR 603.6a): the creature that entered, under a player other than the
/// Aura's controller, is what the trigger is about. The shared opponents-enter trigger is about the opponent player instead,
/// so this Aura names the creature itself.
fn opponent_creature_entered_about_it(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    if to.is(ZoneKind::Battlefield) && q.controller(*new) != q.controller(source) && q.chars(*new).is(CardType::Creature) {
        Fired::about(Target::Object(*new))
    } else {
        None
    }
}

/// "Whenever a creature an opponent controls enters, attach this Aura to that creature." (CR 303.4f, 701.3a): the creature that
/// entered is what the trigger is about. The Aura stays where it is if it can't enchant that creature - one that has left, stopped being a
/// creature or has protection from it (CR 701.3b) - and moves whether or not its controller would have it.
fn attach_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    g.attach(item.object, creature);
    Ok(())
}

/// "Enchant creature" (CR 303.4a) and "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        cantrip_api::when(EventMask::ZONE_CHANGE, opponent_creature_entered_about_it),
        attach_to_that_creature,
        "Whenever a creature an opponent controls enters, attach this Aura to that creature.",
    )],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::ILLUSORY_GAINS
};
