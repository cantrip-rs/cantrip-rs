use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Morbid — This creature enters with two +1/+1 counters on it if a creature died this turn." (CR 207.2c, 614.1c, 700.4):
/// the shared morbid enters helper, two counters, judged as it enters from the history of this turn.
pub static CARD: CardDef = CardDef {
    enters: Some(history::enters_with_plus_one_counters_if_a_creature_died::<2>),
    ..oracle::FESTERHIDE_BOAR
};
