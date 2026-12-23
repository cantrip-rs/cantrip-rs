use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This creature enters with three +1/+1 counters on it." (CR 614.1c, 122.1).
/// "{2}{B}, Remove a +1/+1 counter from this creature: Target player discards a card. Activate only as a sorcery." (CR 118.3, 701.9a):
/// the counter is removed as part of the cost, and an empty counter pool leaves the ability unpayable.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::PlusOne as usize }, 3>),
    abilities: &[ability(
        cost("{2}{B}").and(remove_counters(CounterKind::PlusOne, 1)),
        effects::target_player_discards::<1>,
        "{2}{B}, Remove a +1/+1 counter from this creature: Target player discards a card. Activate only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .sorcery_speed()],
    ..oracle::MINDWARPER
};
