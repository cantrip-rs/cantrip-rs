use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Mutant you control enters, put a +1/+1 counter on that creature and a +1/+1 counter on X-23." (CR 603.2,
/// 603.6a, 122.1): the Mutant that entered is `item.subject`, and it gets its counter only if it is still a permanent that entered
/// and has not left the battlefield since (CR 400.7), which `add_counters_together` checks. The counter on X-23 is put at the same
/// time. The "another" is `another_of_subtype_you_control_enters`, as Baron Strucker, Hydra Overlord's "another Villain you control enters" is.
fn counter_on_that_mutant_and_on_x23(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(mutant) = item.subject else { return Ok(()) };
    g.add_counters_together(&[(mutant, CounterKind::PlusOne, 1), (item.object, CounterKind::PlusOne, 1)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Mutant) }>),
        counter_on_that_mutant_and_on_x23,
        "Whenever another Mutant you control enters, put a +1/+1 counter on that creature and a +1/+1 counter on X-23.",
    )],
    ..oracle::X_23_DEADLY_WEAPON
};
