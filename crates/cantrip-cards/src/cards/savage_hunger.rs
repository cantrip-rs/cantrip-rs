use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::{have_trample, plus_pt}, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a), "Enchanted creature gets +1/+0 and has trample." (CR 613.1f, 613.4c, 702.19a): one
/// sentence in two layers.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, have_trample, "Enchanted creature gets +1/+0 and has trample."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Enchanted creature gets +1/+0 and has trample.").continues(),
    ],
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::SAVAGE_HUNGER
};
