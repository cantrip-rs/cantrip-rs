use cantrip_api::*;
use cantrip_mechanics::{double, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Transform target Incubator token you control. Double the number of +1/+1 counters on it." (CR 701.27a, 701.53b): the
/// target is read first, and if it is still an Incubator as this resolves (CR 608.2b) it transforms, keeping its counters,
/// and then those counters are doubled (CR 701.10e). Nothing happens if it has left or has already transformed, since
/// it is then no Incubator.
fn transform_then_double_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(incubator) = targets::object(g, item, 0) else { return Ok(()) };
    tokens::transform_target_incubator(g, item)?;
    double::counters(g, &[incubator], CounterKind::PlusOne);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::incubate_n::<2>, "When this creature enters, incubate 2."),
        ability(cost("{5}"), transform_then_double_counters, "{5}: Transform target Incubator token you control. Double the number of +1/+1 counters on it.")
            .targets(&[tokens::INCUBATOR_YOU_CONTROL]),
    ],
    ..oracle::ELVISH_VATKEEPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
