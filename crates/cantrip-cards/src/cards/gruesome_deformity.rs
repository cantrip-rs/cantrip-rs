use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::have_intimidate,
        "Enchanted creature has intimidate.",
    )],
    ..oracle::GRUESOME_DEFORMITY
};
