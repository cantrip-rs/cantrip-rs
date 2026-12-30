use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -1/-1 until end of turn. Put a +1/+1 counter on this creature." (CR 611.2a, 122.1a): the -1/-1 is the
/// target's and the counter is this creature's, both from the one ability. A single-target ability whose target is gone does not
/// resolve at all (CR 608.2b), so the engine leaves the counter off as well.
fn target_creature_gets_minus_one_and_this_gets_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-1, -1>(g, item)?;
    g.end_sentence();
    effects::plus_one_counter_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}{B}"),
        target_creature_gets_minus_one_and_this_gets_a_counter,
        "{2}{B}{B}: Target creature gets -1/-1 until end of turn. Put a +1/+1 counter on this creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CONSUMPTIVE_GOO
};
