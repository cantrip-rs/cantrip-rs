use cantrip_api::*;
use cantrip_mechanics::{attach, protection, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant creature. Enchanted creature gets +2/+1 and has protection from white." (CR 303.4, 613.4c, 702.16a): the Aura's
/// +2/+1 in layer 7c and protection in layer 6, both on the creature it is attached to. This Aura is black, so the
/// protection does not make it fall off (CR 702.16c).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 1>, "Enchanted creature gets +2/+1."),
        static_ability(
            Layer::Ability,
            attach::attached_object,
            protection::from_color::<{ Color::White as u8 }>,
            "Enchanted creature has protection from white.",
        ),
    ],
    enchant: Some(targets::CREATURE),
    madness: Some(mana("{B}")),
    ..oracle::STRENGTH_OF_LUNACY
};
