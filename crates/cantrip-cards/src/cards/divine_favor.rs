use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_life_amount::<3>,
        "When this Aura enters, you gain 3 life.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_pt::<1, 3>,
        "Enchanted creature gets +1/+3.",
    )],
    ..oracle::DIVINE_FAVOR
};
