use cantrip_api::*;
use cantrip_mechanics::triggers::{another_nontoken_you_control_enters, CREATURE_TYPE};
use cantrip_mechanics::{haste_until_end_of_turn, statics};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on it. It gains haste until end of turn." (CR 122.1, 611.2a, 608.2c): two sentences on the creature that
/// entered (the trigger's subject), in order. One that has left the battlefield gets neither.
fn counter_then_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.end_sentence();
    haste_until_end_of_turn(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::other_creatures_you_control, statics::have_trample, "Other creatures you control have trample.")],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_nontoken_you_control_enters::<CREATURE_TYPE>),
        counter_then_haste,
        "Whenever another nontoken creature you control enters, put a +1/+1 counter on it. It gains haste until end of turn.",
    )],
    ..oracle::SURRAK_AND_GORECLAW
};
