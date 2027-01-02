use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, bestow, lands, statics::{base_pt, color_alone, creature_of_subtype_alone}};
use cantrip_oracle as oracle;

const ELK: &str = "Enchanted creature loses all abilities and is a green Elk creature with base power and toughness 3/3.";

/// "Enchanted creature loses all abilities and is a green Elk creature with base power and toughness 3/3": one static ability,
/// an effect in each of four layers, all at the timestamp of the Elk (CR 613.6, 613.7e). It loses all other card types,
/// colors and creature types (the rulings).
const STATICS: &[StaticDef] = &[
    static_ability(Layer::Type, attached_object, creature_of_subtype_alone::<{ lands::sub(Subtype::Elk) }>, ELK),
    static_ability(Layer::Color, attached_object, color_alone::<{ Color::Green as u8 }>, ELK).continues(),
    loses_all_abilities(attached_object, ELK).continues(),
    static_ability(Layer::PtSet, attached_object, base_pt::<3, 3>, ELK).continues(),
];

/// Bestow {1}{G} (CR 702.103).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::TRICKSTERS_ELK);

pub static CARD: CardDef = CardDef {
    statics: STATICS,
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{1}{G}"),
    ..oracle::TRICKSTERS_ELK
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
