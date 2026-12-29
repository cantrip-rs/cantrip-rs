use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it." (CR 107.3m, 614.1c) and "{3}: Put a +1/+1 counter on this creature. Any
/// player may activate this ability." (CR 602.2): the counter goes on this creature whoever activated it.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(
        cost("{3}"),
        effects::plus_one_counter_on_this,
        "{3}: Put a +1/+1 counter on this creature. Any player may activate this ability.",
    )
    .any_player_may_activate()],
    ..oracle::FERAL_HYDRA
};
