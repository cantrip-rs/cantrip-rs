use cantrip_api::*;
use cantrip_mechanics::{effects, modular, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<1>),
    abilities: &[
        ability(
            sacrifice(1, targets::filters::artifact),
            effects::plus_one_counter_on_this,
            "Sacrifice an artifact: Put a +1/+1 counter on this creature.",
        ),
        modular::TRIGGER,
    ],
    ..oracle::ARCBOUND_RAVAGER
};
