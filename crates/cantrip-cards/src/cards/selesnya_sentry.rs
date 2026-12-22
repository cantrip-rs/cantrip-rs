use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{5}{G}"), regenerate::this_effect, "{5}{G}: Regenerate this creature."),
    ],
    ..oracle::SELESNYA_SENTRY
};
