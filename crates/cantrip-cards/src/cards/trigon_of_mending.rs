use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Charge as usize }, 3>),
    abilities: &[
        ability(cost("{W}{W}").and(TAP), effects::charge_counters_on_self::<1>,
            "{W}{W}, {T}: Put a charge counter on this artifact."),
        ability(cost("{2}").and(TAP).and(remove_counters(CounterKind::Charge, 1)), effects::target_player_gains::<3>,
            "{2}, {T}, Remove a charge counter from this artifact: Target player gains 3 life.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::TRIGON_OF_MENDING
};
