use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Disappear \u{2014} This creature enters with two +1/+1 counters on it if a permanent left the battlefield under your control this
/// turn" (CR 614.1c, 122.6, 207.2c): the shared revolt enters helper, two counters, judged as it enters.
pub static CARD: CardDef = CardDef {
    enters: Some(history::enters_with_plus_one_counters_if_a_permanent_left::<2>),
    ..oracle::PUTRID_PALS
};
