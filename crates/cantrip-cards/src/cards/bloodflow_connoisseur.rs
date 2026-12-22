use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        sacrifice(1, targets::filters::creature),
        effects::plus_one_counter_on_this,
        "Sacrifice a creature: Put a +1/+1 counter on this creature.",
    ),
    ],
    ..oracle::BLOODFLOW_CONNOISSEUR
};
