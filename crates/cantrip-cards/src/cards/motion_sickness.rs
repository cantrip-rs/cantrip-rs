use cantrip_api::*;
use cantrip_mechanics::{
    attach::{attached_to_it, tap_enchanted},
    effects, targets,
    triggers::THIS_ENTERS,
};
use cantrip_oracle as oracle;

/// "Whenever you visit an Attraction" (CR 702.159a): an Attraction was visited by this Aura's controller. Only this card reads the
/// visit as a trigger of an Aura, so the matcher is local.
fn you_visit_an_attraction(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttractionVisited { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "You may attach this Aura to target tapped creature" (CR 701.3a, 303.4d): the choice is made as the ability resolves, and
/// nothing happens if the creature is no longer a legal target (CR 608.2b). The Aura moves, so it is no longer attached to the
/// creature it was on.
fn may_attach_this_to_target_tapped_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.target_legal(item, 0) {
        return Ok(());
    }
    let Target::Object(creature) = item.target(0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Attach)? {
        g.attach(item.object, creature);
    }
    Ok(())
}

/// "Enchant creature. When this Aura enters, tap enchanted creature. Enchanted creature doesn't untap during its controller's untap
/// step. Whenever you visit an Attraction, you may attach this Aura to target tapped creature." (CR 303.4, 502.3, 702.159a)
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        triggered(THIS_ENTERS, tap_enchanted, "When this Aura enters, tap enchanted creature."),
        triggered(
            when_asked(EventMask::ATTRACTION_VISITED, you_visit_an_attraction),
            may_attach_this_to_target_tapped_creature,
            "Whenever you visit an Attraction, you may attach this Aura to target tapped creature.",
        )
        .targets(&[targets::TAPPED_CREATURE]),
    ],
    untap_bans: &[attached_to_it],
    ..oracle::MOTION_SICKNESS
};
