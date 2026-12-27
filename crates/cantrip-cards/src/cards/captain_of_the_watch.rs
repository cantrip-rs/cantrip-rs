use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, other_creatures_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

const OTHER_SOLDIERS: &str = "Other Soldier creatures you control get +1/+1 and have vigilance.";

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6): vigilance in layer 6, then +1/+1 in layer 7c to the same creatures.
    statics: &[
        static_ability(Layer::Ability, other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Soldier) }>, have_vigilance, OTHER_SOLDIERS),
        static_ability(Layer::PtModify, other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Soldier) }>, plus_pt::<1, 1>, OTHER_SOLDIERS).continues(),
    ],
    abilities: &[triggered(triggers::THIS_ENTERS, tokens::create_soldiers::<3>, "When this creature enters, create three 1/1 white Soldier creature tokens.")],
    ..oracle::CAPTAIN_OF_THE_WATCH
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
