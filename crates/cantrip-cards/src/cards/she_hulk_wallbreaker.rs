use cantrip_api::*;
use cantrip_mechanics::{lands, statics, targets};
use cantrip_oracle as oracle;

/// "Whenever a Hero you control becomes blocked" (CR 509.3c), once however many creatures block it; about that Hero. The word Hero is
/// read through this card's text (CR 612.2).
fn a_hero_you_control_becomes_blocked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::BecameBlocked { attacker, .. } = *event else { return None };
    let hero = q.words(me.source).subtype(Subtype::Hero);
    if q.controller(attacker) == me.controller && q.chars(attacker).has_subtype(hero) { Fired::about(Target::Object(attacker)) } else { None }
}

/// "Put a +1/+1 counter on that Hero for each creature blocking it." (CR 122.1, 608.2h): the creatures blocking it as the ability
/// resolves.
fn a_counter_for_each_blocker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(hero) = item.subject else { return Ok(()) };
    if targets::permanent(g, hero) {
        let blockers = g.creatures_blocking(hero).len() as i32;
        g.add_counters(hero, CounterKind::PlusOne, blockers);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Hero) }>,
        statics::have_trample,
        "Other Heroes you control have trample.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::BECAME_BLOCKED, a_hero_you_control_becomes_blocked),
        a_counter_for_each_blocker,
        "Whenever a Hero you control becomes blocked, put a +1/+1 counter on that Hero for each creature blocking it.",
    )],
    ..oracle::SHE_HULK_WALLBREAKER
};
