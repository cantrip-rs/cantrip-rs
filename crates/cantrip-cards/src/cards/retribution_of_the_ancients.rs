use cantrip_api::pay::{chosen, PayPart, PayParts, PayRule};
use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Remove X +1/+1 counters from among creatures you control": X is announced with the activation, none of them too (CR 107.1c,
/// 107.3a, 118.3), where `chosen::REMOVE_X_COUNTERS_AMONG_ONE_OR_MORE` asks for one at least.
static REMOVE_X_COUNTERS_AMONG: PayRule = PayRule { least: 0, ..chosen::REMOVE_X_COUNTERS_AMONG_ONE_OR_MORE };

const REMOVE_X_PLUS_ONE_COUNTERS: Cost = Cost {
    parts: PayParts::of(PayPart {
        x: true,
        kind: Some(CounterKind::PlusOne),
        filter: Some(targets::filters::creature),
        ..PayPart::new(&REMOVE_X_COUNTERS_AMONG, 0)
    }),
    ..Cost::NONE
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::mana(mana("{B}")).and(REMOVE_X_PLUS_ONE_COUNTERS),
        effects::target_creature_gets_x_times::<-1, -1>,
        "{B}, Remove X +1/+1 counters from among creatures you control: Target creature gets -X/-X until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::RETRIBUTION_OF_THE_ANCIENTS
};
