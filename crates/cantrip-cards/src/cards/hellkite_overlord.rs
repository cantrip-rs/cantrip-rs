use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{R}"),
            effects::this_gets::<1, 0>,
            "{R}: This creature gets +1/+0 until end of turn.",
        ),
        ability(cost("{B}{G}"), regenerate::this_effect, "{B}{G}: Regenerate this creature."),
    ],
    ..oracle::HELLKITE_OVERLORD
};
