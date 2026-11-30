use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    // "Sacrifice a creature: Put a +1/+1 counter on this creature." The sacrifice is the activation's cost (CR 602.2b,
    // 701.21a): any creature its controller controls, this one included - then the counter has no permanent to go on
    // (CR 400.7).
    abilities: &[ability(
        sacrifice(1, targets::filters::creature),
        effects::plus_one_counter_on_this,
        "Sacrifice a creature: Put a +1/+1 counter on this creature.",
    )],
    ..oracle::CARRION_FEEDER
};
