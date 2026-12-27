use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Whenever this creature crews a Vehicle" (CR 702.122, 603.2): the creature itself tapped to crew, in any phase. The ability is
/// about the Vehicle it crewed.
fn this_crews_a_vehicle(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Crewed { creature, vehicle, .. } = event else { return None };
    if *creature != me.source {
        return None;
    }
    Fired::about(Target::Object(*vehicle))
}

/// "That Vehicle gets +1/+1 until end of turn" (CR 611.2a): one instruction on the Vehicle the trigger is about; nothing if it is
/// no longer the permanent it was on the battlefield (CR 400.7).
fn that_vehicle_gets_plus_one_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(vehicle) = item.subject.object() else { return Ok(()) };
    instruction(g, |g| {
        cantrip_mechanics::pump(g, item.object, vehicle, 1, 1);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::scry_two, "When this creature enters, scry 2."),
        triggered(
            when_asked(EventMask::CREWED, this_crews_a_vehicle),
            that_vehicle_gets_plus_one_plus_one,
            "Whenever this creature crews a Vehicle, that Vehicle gets +1/+1 until end of turn.",
        ),
    ],
    ..oracle::VETERAN_MOTORIST
};
