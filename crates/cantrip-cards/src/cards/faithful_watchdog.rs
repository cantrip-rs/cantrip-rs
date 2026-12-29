use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature enters with three +1/+1 counters on it" (CR 614.1c, 122.1). Vigilance is from its oracle keywords.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<3>),
    ..oracle::FAITHFUL_WATCHDOG
};
