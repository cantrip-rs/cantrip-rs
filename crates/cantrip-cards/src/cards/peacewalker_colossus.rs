use cantrip_api::*;
use cantrip_mechanics::{crew::crew, targets};
use cantrip_oracle as oracle;

/// "Another target Vehicle you control" (CR 115.1).
fn another_vehicle_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && (targets::VEHICLE_YOU_CONTROL.filter)(q, asker, t)
}

/// "Becomes an artifact creature until end of turn" (CR 301.7b): it keeps what else it is, and is not crewed by this.
fn the_target_becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(vehicle) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, vehicle, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{W}"),
            the_target_becomes_a_creature,
            "{1}{W}: Another target Vehicle you control becomes an artifact creature until end of turn.",
        )
        .targets(&[target(another_vehicle_you_control)]),
        crew(4, "Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::PEACEWALKER_COLOSSUS
};
