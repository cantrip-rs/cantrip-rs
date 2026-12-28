use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature you control of the chosen type enters" (CR 603.2, 603.6a, 205.3m): the creature is of the type
/// chosen for this ability (`Query::linked_to`, CR 607.2d) as it enters. With no type chosen nothing is of it.
fn another_creature_of_the_chosen_type_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_creature_you_control_enters(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    let chosen = q.state().chosen_subtype(q.linked_to(me))?;
    q.chars(creature).has_subtype(chosen).then_some(fired)
}

/// Changeling is printed (CR 702.73a). "As this creature enters, choose a creature type." (CR 614.12a)
pub static CARD: CardDef = CardDef {
    enters: Some(chosen_type::enters_choosing_a_creature_type),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_creature_of_the_chosen_type_enters),
        effects::plus_one_counter_on_this,
        "Whenever another creature you control of the chosen type enters, put a +1/+1 counter on this creature.",
    )],
    ..oracle::BLOODLINE_PRETENDER
};
