use cantrip_api::*;
use cantrip_mechanics::{choose, snow, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[
        ability(cost("{1}, {T}"), choose::may_tap_or_untap_its_target, "{1}, {T}: You may tap or untap target permanent. Activate only if you control four or more snow permanents.")
            .targets(&[targets::PERMANENT])
            .condition(snow::four_or_more_snow_permanents),
    ],
    ..oracle::RIMEWIND_TASKMAGE
};
