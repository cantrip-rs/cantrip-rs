use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// Voja, a legendary 2/2 green and white Wolf creature token (CR 111.4, 205.4a).
pub static VOJA: CardDef = CardDef {
    name: "Voja",
    has_cost: false,
    colors: Some(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Wolf]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};

/// "Create Voja, a legendary 2/2 green and white Wolf creature token." (CR 111.1).
fn create_voja(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &VOJA, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, create_voja, "{T}: Create Voja, a legendary 2/2 green and white Wolf creature token.")],
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Green as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other green creatures you control get +1/+1.",
        ),
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::White as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other white creatures you control get +1/+1.",
        ),
    ],
    ..oracle::TOLSIMIR_WOLFBLOOD
};

pub static EXTRA: &[&CardDef] = &[&VOJA];
