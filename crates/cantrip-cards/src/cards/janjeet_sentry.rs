use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        ability(TAP.and(Cost::pay_energy(2)), choose::may_tap_or_untap_its_target, "{T}, Pay {E}{E}: You may tap or untap target artifact or creature.")
            .targets(&[targets::ARTIFACT_OR_CREATURE]),
    ],
    ..oracle::JANJEET_SENTRY
};
