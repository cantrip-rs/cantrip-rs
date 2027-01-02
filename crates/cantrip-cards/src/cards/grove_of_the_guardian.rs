use cantrip_api::*;
use cantrip_mechanics::{card_types, tokens, untapped_you_control};
use cantrip_oracle as oracle;

/// The 8/8 green and white Elemental creature token with vigilance that Grove of the Guardian makes (CR 111.1, 111.4).
pub static ELEMENTAL_8_8: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(8),
    toughness: Some(8),
    keywords: Keywords::of(&[Keyword::Vigilance]),
    text: "Vigilance",
    ..token!(Elemental)
};

/// "{3}{G}{W}, {T}, Tap two untapped creatures you control, Sacrifice this land: Create an 8/8 green and white Elemental creature
/// token with vigilance." (CR 602.2b, 118.3): the costs are paid together, so the two creatures are tapped as the land is.
fn create_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELEMENTAL_8_8, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_8_8];

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}{G}{W}")
                .and(TAP)
                .and(Cost::tap_untapped(2, untapped_you_control::<{ card_types(&[CardType::Creature]) }>))
                .and(SACRIFICE_THIS),
            create_elemental,
            "{3}{G}{W}, {T}, Tap two untapped creatures you control, Sacrifice this land: Create an 8/8 green and white Elemental creature token with vigilance.",
        ),
    ],
    ..oracle::GROVE_OF_THE_GUARDIAN
};
