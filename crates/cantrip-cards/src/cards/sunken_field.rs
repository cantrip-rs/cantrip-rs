use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Counter target spell unless its controller pays {1}.\"",
    )],
    delayed: &[ability(TAP, effects::counter_first_target_unless_pays::<1>, "{T}: Counter target spell unless its controller pays {1}.")
        .targets(&[targets::SPELL])],
    enchant: Some(targets::LAND),
    ..oracle::SUNKEN_FIELD
};
