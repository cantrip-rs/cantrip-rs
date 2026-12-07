use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this artifact enters, put a -1/-1 counter on target creature." (CR 122.1a, 603.6a); "{4}, {T}: Proliferate."
/// (CR 701.34a): its controller chooses any number of permanents and players that have a counter, and each chosen gets
/// another counter of each kind already there.
fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::minus_one_counters_on_target::<1>, "When this artifact enters, put a -1/-1 counter on target creature.")
            .targets(&[targets::CREATURE]),
        ability(cost("{4}").and(TAP), proliferate, "{4}, {T}: Proliferate."),
    ],
    ..oracle::CONTAGION_CLASP
};
