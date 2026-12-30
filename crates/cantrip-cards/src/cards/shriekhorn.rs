use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This artifact enters with three charge counters on it." (CR 122.6, 614.1c)
/// "{T}, Remove a charge counter from this artifact: Target player mills two cards." (CR 701.17a)
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Charge as usize }, 3>),
    abilities: &[ability(
        TAP.and(remove_counters(CounterKind::Charge, 1)),
        effects::target_player_mills::<2>,
        "{T}, Remove a charge counter from this artifact: Target player mills two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::SHRIEKHORN
};
