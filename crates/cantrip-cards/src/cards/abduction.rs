use cantrip_api::*;
use cantrip_mechanics::{attach, attach::attached_object, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When enchanted creature dies, return that card to the battlefield under its owner's control." (CR 603.10a, 400.7): the creature the
/// trigger is about, as it last was on the battlefield, comes back to the battlefield under its owner's control, a new object.
fn return_that_creature_to_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    effects::return_what_it_became(g, creature, false, &[])?;
    Ok(())
}

/// "Enchant creature" (CR 303.4a). "When this Aura enters, untap enchanted creature." (CR 603.6a, 701.26a). "You control enchanted
/// creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e), for as long as it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        triggered(triggers::THIS_ENTERS, attach::untap_enchanted, "When this Aura enters, untap enchanted creature."),
        triggered(
            triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
            return_that_creature_to_the_battlefield,
            "When enchanted creature dies, return that card to the battlefield under its owner's control.",
        ),
    ],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::ABDUCTION
};
