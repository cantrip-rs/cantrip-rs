use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, other_of_subtype_you_control};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{lands, tokens};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 3/3 green Dinosaur creature token with trample." (CR 603.6a, 701.7, 111.1.)
fn create_a_dinosaur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GREEN_DINOSAUR_TRAMPLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        create_a_dinosaur,
        "When this creature enters, create a 3/3 green Dinosaur creature token with trample.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Dinosaur) }>,
        have_haste,
        "Other Dinosaurs you control have haste.",
    )],
    ..oracle::REGISAUR_ALPHA
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_DINOSAUR_TRAMPLE];
