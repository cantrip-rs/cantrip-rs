use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{delayed, fight, targets};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on it at the beginning of the next end step" (CR 603.7): the creature that fought is the delayed ability's
/// subject. A fight during an end step waits for the following turn's.
fn counters_at_the_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_next_end_step(g, item, 0, item.subject);
    Ok(())
}

/// The creature that fought gets them only while it is still the same permanent (CR 400.7), whoever controls it by then.
fn put_two_counters_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject {
        g.add_counters(it, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, fight::may_have_this_fight_first_target, "When this creature enters, you may have it fight target creature you don't control.")
            .targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
        triggered(
            when_asked(EventMask::FOUGHT, fight::creature_you_control_fights),
            counters_at_the_next_end_step,
            "Whenever a creature you control fights, put two +1/+1 counters on it at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(put_two_counters_on_it, "Put two +1/+1 counters on it at the beginning of the next end step.")],
    ..oracle::FOE_RAZER_REGENT
};
