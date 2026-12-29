use cantrip_api::*;
use cantrip_mechanics::{lands, protection, statics, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The 1/0 blue Elemental creature token (CR 111.4).
pub static ELEMENTAL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(0),
    ..token!(Elemental)
};

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::Red as u8 }>("Protection from red"),
        static_ability(
            Layer::PtModify,
            statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Elemental) }>,
            statics::plus_pt::<1, 1>,
            "Elemental creatures you control get +1/+1.",
        ),
    ],
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| tokens::create_tokens_equal_to_devotion(g, item, Color::Blue, &ELEMENTAL),
        "When this creature enters, create a number of 1/0 blue Elemental creature tokens equal to your devotion to blue.",
    )],
    ..oracle::MASTER_OF_WAVES
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL];
