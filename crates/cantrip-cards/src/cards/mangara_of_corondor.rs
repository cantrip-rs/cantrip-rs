use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Exile Mangara and target permanent." The exile happens as the ability resolves (CR 608.2b), not as a cost.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::exile_this_and_first_target, "{T}: Exile Mangara and target permanent.")
            .targets(&[targets::PERMANENT]),
    ],
    ..oracle::MANGARA_OF_CORONDOR
};
