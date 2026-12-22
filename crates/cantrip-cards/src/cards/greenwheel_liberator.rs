use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Revolt \u{2014} This creature enters with two +1/+1 counters on it if a permanent left the battlefield under your control this
/// turn." (CR 207.2c, 614.1c): the shared revolt enters helper, two counters, judged as it enters from the history of this turn.
pub static CARD: CardDef = CardDef {
    enters: Some(history::enters_with_plus_one_counters_if_a_permanent_left::<2>),
    ..oracle::GREENWHEEL_LIBERATOR
};
