use cantrip_api::*;
use cantrip_mechanics::{crew::crew, targets};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle becomes crewed" (CR 702.122, 603.2): each time a crew ability of it resolves, whether or not it was
/// already a creature (the ruling).
fn this_becomes_crewed(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameCrewed { permanent } if *permanent == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Other target Vehicle you control" (CR 115.1).
fn other_vehicle_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && (targets::VEHICLE_YOU_CONTROL.filter)(q, asker, t)
}

/// "Becomes an artifact creature until end of turn" (CR 301.7b): with its printed power and toughness, and that is no
/// crewing of it (the rulings).
fn the_target_becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(vehicle) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, vehicle, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_CREWED, this_becomes_crewed),
            the_target_becomes_a_creature,
            "Whenever this Vehicle becomes crewed, up to one other target Vehicle you control becomes an artifact creature until end of turn.",
        )
        .targets(&[target(other_vehicle_you_control).optional()]),
        crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::MOBILIZER_MECH
};
