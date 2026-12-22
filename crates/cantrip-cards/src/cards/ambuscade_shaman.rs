use cantrip_api::*;
use cantrip_mechanics::{dash, pump, triggers};
use cantrip_oracle as oracle;

/// "That creature gets +2/+2 until end of turn" (CR 611.2a): the creature the trigger is about, as it resolves.
fn that_creature_gets_plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        pump(g, item.object, creature, 2, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::CREATURE }>),
        that_creature_gets_plus_two,
        "Whenever this creature or another creature you control enters, that creature gets +2/+2 until end of turn.",
    )],
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{3}{B}"), "Dash {3}{B}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::AMBUSCADE_SHAMAN
};
