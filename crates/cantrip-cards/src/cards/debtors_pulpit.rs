use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Tap target creature.\"",
    )],
    delayed: &[ability(TAP, effects::tap_targets, "{T}: Tap target creature.").targets(&[targets::CREATURE])],
    enchant: Some(targets::LAND),
    ..oracle::DEBTORS_PULPIT
};
