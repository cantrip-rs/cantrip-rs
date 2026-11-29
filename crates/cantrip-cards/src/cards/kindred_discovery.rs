use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control of the chosen type enters or attacks" (CR 603.2, 603.6a, 508.3a): one ability with two
/// trigger events - a creature entering the battlefield under this enchantment's controller's control, judged as it entered
/// (this enchantment entering beside it included, since the type is chosen as it enters: the 2022-06-10 ruling), or a
/// creature of theirs declared as an attacker, each in its own event. Either way the creature has to be the creature type
/// chosen for this ability (`Query::linked_to`, CR 205.3) as the event happens. With no type chosen nothing is of it (the
/// 2017-08-25 ruling).
fn creature_you_control_of_the_chosen_type_enters_or_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_enters(q, me, event).or_else(|| triggers::creature_you_control_attacks(q, me, event))?;
    let Target::Object(creature) = fired.subject else { return None };
    let chosen = q.state().chosen_subtype(q.linked_to(me))?;
    q.chars(creature).has_subtype(chosen).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    enters: Some(chosen_type::enters_choosing_a_creature_type),
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::ATTACKS.0), creature_you_control_of_the_chosen_type_enters_or_attacks),
        |g, item| effects::draw(g, item, 1),
        "Whenever a creature you control of the chosen type enters or attacks, draw a card.",
    )],
    ..oracle::KINDRED_DISCOVERY
};
