use cantrip_api::*;
use cantrip_mechanics::{devotion, lands, protection, statics, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The 1/0 blue Elemental creature token (CR 111.4).
pub static ELEMENTAL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(0),
    ..token!(Elemental)
};

/// "Create a number of [tokens] equal to your devotion to blue" (CR 111.1, 700.5): the devotion as the ability resolves, the color word
/// read through the ability's text (CR 612).
fn create_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = devotion::devotion(g, item.controller, g.words(item.object).color(Color::Blue));
    tokens::create(g, item.controller, &ELEMENTAL, n)?;
    Ok(())
}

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
        create_elementals,
        "When this creature enters, create a number of 1/0 blue Elemental creature tokens equal to your devotion to blue.",
    )],
    ..oracle::MASTER_OF_WAVES
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL];
