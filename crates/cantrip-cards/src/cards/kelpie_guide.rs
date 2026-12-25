use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::untap_targets, "{T}: Untap another target permanent you control.")
            .targets(&[targets::ANOTHER_PERMANENT_YOU_CONTROL]),
        ability(TAP, effects::tap_targets, "{T}: Tap target permanent. Activate only if you control eight or more lands.")
            .targets(&[targets::PERMANENT])
            .condition(cantrip_mechanics::you_control_at_least_n_lands::<8>),
    ],
    ..oracle::KELPIE_GUIDE
};
