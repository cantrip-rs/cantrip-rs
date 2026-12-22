use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{5}").and(TAP), effects::tap_targets, "{5}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::SPINNING_WHEEL
};
