use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Morbid — This creature enters with four +1/+1 counters on it if a creature died this turn." (CR 207.2c, 614.1c, 700.4): the
/// shared morbid enters helper, judged as the creature enters from the history of this turn. Trample is from the card's text.
pub static CARD: CardDef = CardDef {
    enters: Some(history::enters_with_plus_one_counters_if_a_creature_died::<4>),
    ..oracle::GRAVETILLER_WURM
};
