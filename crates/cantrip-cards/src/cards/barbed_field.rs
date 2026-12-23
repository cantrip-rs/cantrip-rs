use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: This land deals 1 damage to any target.\"",
    )],
    delayed: &[ability(TAP, effects::damage_first_target::<1>, "{T}: This land deals 1 damage to any target.").targets(&[targets::ANY])],
    enchant: Some(targets::LAND),
    ..oracle::BARBED_FIELD
};
