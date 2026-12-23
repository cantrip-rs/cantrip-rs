use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::charge_counters_on_self::<1>, "{T}: Put a charge counter on this artifact."),
        ability(
            TAP.and(remove_counters(CounterKind::Charge, 3)),
            effects::destroy_first_target,
            "{T}, Remove three charge counters from this artifact: Destroy target permanent.",
        )
        .targets(&[targets::PERMANENT]),
    ],
    ..oracle::LUX_CANNON
};
