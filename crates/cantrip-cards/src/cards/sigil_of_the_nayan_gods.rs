use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        statics::plus_one_plus_one_per_creature_you_control,
        "Enchanted creature gets +1/+1 for each creature you control.",
    )],
    abilities: &[triggers::cycling(mana("{G/W}"), "Cycling {G/W} ({G/W}, Discard this card: Draw a card.)")],
    ..oracle::SIGIL_OF_THE_NAYAN_GODS
};
