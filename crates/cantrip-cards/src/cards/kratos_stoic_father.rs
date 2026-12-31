use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a God dies" (CR 603.10a, 700.4): any God, whoever controls it, Kratos too, as it last was on the battlefield; "God"
/// through the text's words (CR 612.2).
fn a_god_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying(q, me.source, triggers::Which::A, event, |q, old| q.chars(old).has_subtype(q.words(me.source).subtype(Subtype::God)))?;
    Fired::PLAIN
}

/// "Put a number of +1/+1 counters on target creature equal to the number of experience counters you have" (CR 122.1, 608.2h):
/// counted as the ability resolves.
fn counters_for_experience(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let experience = g.state().player(item.controller).experience() as i32;
    g.add_counters(creature, CounterKind::PlusOne, experience);
    Ok(())
}

/// "Partner—Father & son" is deck construction only (CR 702.124i).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::God) }>),
            effects::get_an_experience_counter,
            "Whenever you attack with one or more Gods, you get an experience counter.",
        )
        .once_per_batch(),
        triggered(when_asked(EventMask::ZONE_CHANGE, a_god_dies), effects::get_an_experience_counter, "Whenever a God dies, you get an experience counter."),
        triggered(
            triggers::YOUR_END_STEP,
            counters_for_experience,
            "At the beginning of your end step, put a number of +1/+1 counters on target creature equal to the number of experience counters you have.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::KRATOS_STOIC_FATHER
};
