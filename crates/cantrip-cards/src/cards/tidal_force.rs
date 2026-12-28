use cantrip_api::*;
use cantrip_mechanics::triggers::EACH_UPKEEP;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(EACH_UPKEEP, choose::may_tap_or_untap_its_target, "At the beginning of each upkeep, you may tap or untap target permanent.")
        .targets(&[targets::PERMANENT])],
    ..oracle::TIDAL_FORCE
};
