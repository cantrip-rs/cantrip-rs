use cantrip_api::*;
use cantrip_mechanics::{attach, statics, suspend, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[suspend::ability(mana("{G}"), "Suspend 2\u{2014}{G}")],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<2, 2>,
        "Enchanted creature gets +2/+2.",
    )],
    enchant: Some(targets::CREATURE),
    suspend: Some(SuspendDef { count: 2, cost: mana("{G}") }),
    ..oracle::PETRIFIED_PLATING
};
