use cantrip_api::*;
use cantrip_mechanics::{choose, effects, triggers};
use cantrip_oracle as oracle;

/// What Denry Klin may enter with, in the order offered.
const COUNTERS: [CounterKind; 3] = [CounterKind::PlusOne, CounterKind::FirstStrike, CounterKind::Vigilance];

/// "Denry Klin enters with your choice of a +1/+1, first strike, or vigilance counter on it." (CR 614.1c, 614.12a, 122.1b)
fn enters_with_your_choice(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let chosen = choose::one_of(g, entering.controller, entering.object, COUNTERS.map(Label::Counter).to_vec())?;
    entering.counters[COUNTERS[chosen as usize] as usize] += 1;
    Ok(())
}

/// "Put the same number of each kind of counter on that creature.": the counters stay on Denry Klin.
fn the_same_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        effects::put_counters_of_on(g, item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_your_choice),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>),
        the_same_counters,
        "Whenever a nontoken creature you control enters, if Denry Klin has counters on it, put the same number of each kind of counter on that creature.",
    )
    .condition(triggers::this_has_counters)],
    ..oracle::DENRY_KLIN_EDITOR_IN_CHIEF
};
