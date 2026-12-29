use cantrip_api::*;
use cantrip_mechanics::{lands, protection, tokens, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// The 3/3 green Badger creature token (CR 111.4, 205.3m). Only this card makes it exactly, so it is defined here.
pub static BADGER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Badger)
};

/// "Create a 3/3 green Badger creature token" as an effect (CR 111.1): one `BADGER` under the controller of the resolving
/// ability.
fn create_a_3_3_badger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BADGER, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&BADGER];

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from_type::<{ CardType::Planeswalker as u8 }>("Protection from planeswalkers"),
        protection::from_subtype::<{ Subtype::Wizard as u16 }>("Protection from Wizards"),
        characteristic_defining(
            Layer::PtDefine,
            lands::power_and_toughness_are_lands_you_control,
            "Greensleeves's power and toughness are each equal to the number of lands you control.",
        )
        .lost_pt(0, 0),
    ],
    abilities: &[triggered(
        LANDFALL,
        create_a_3_3_badger,
        "Landfall \u{2014} Whenever a land you control enters, create a 3/3 green Badger creature token.",
    )],
    ..oracle::GREENSLEEVES_MARO_SORCERER
};
