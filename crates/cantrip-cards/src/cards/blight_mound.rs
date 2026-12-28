use cantrip_api::*;
use cantrip_mechanics::statics::{attacking_of_subtype_you_control, have_menace, plus_pt};
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "Attacking Pests you control get +1/+0 and have menace.";

fn create_a_pest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PEST, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6): menace in layer 6, then +1/+0 in layer 7c.
    statics: &[
        static_ability(Layer::Ability, attacking_of_subtype_you_control::<{ lands::sub(Subtype::Pest) }>, have_menace, TEXT),
        static_ability(Layer::PtModify, attacking_of_subtype_you_control::<{ lands::sub(Subtype::Pest) }>, plus_pt::<1, 0>, TEXT).continues(),
    ],
    abilities: &[triggered(
        triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        create_a_pest,
        "Whenever a nontoken creature you control dies, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\"",
    )],
    ..oracle::BLIGHT_MOUND
};

/// The Pest token it makes.
pub static EXTRA: &[&CardDef] = &[&tokens::PEST];
