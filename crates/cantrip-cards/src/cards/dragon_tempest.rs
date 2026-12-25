use cantrip_api::*;
use cantrip_mechanics::triggers::{CREATURE_YOU_CONTROL_WITH_FLYING_ENTERS, DRAGON_YOU_CONTROL_ENTERS};
use cantrip_mechanics::{effects, haste_until_end_of_turn, targets};
use cantrip_oracle as oracle;

/// "It gains haste until end of turn." (CR 611.2a, 514.2): the creature that entered; if it has left the battlefield by now it
/// is a new object (CR 400.7), and nothing gains haste.
fn hasten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    haste_until_end_of_turn(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CREATURE_YOU_CONTROL_WITH_FLYING_ENTERS,
            hasten,
            "Whenever a creature you control with flying enters, it gains haste until end of turn.",
        ),
        triggered(
            DRAGON_YOU_CONTROL_ENTERS,
            effects::subject_deals_damage_equal_to_dragons_you_control_to_target,
            "Whenever a Dragon you control enters, it deals X damage to any target, where X is the number of Dragons you control.",
        )
        .targets(&[targets::ANY.labelled("Any target for the Dragon to deal damage to")]),
    ],
    ..oracle::DRAGON_TEMPEST
};
