use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 3/4 colorless Gargoyle artifact creature token with flying (CR 111.4): no colors, as the text names none.
pub static GARGOYLE: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(3),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Gargoyle)
};

/// "Create a 3/4 colorless Gargoyle artifact creature token with flying." (CR 111.1)
fn create_a_gargoyle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GARGOYLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{5}").and(TAP).and(SACRIFICE_THIS),
            create_a_gargoyle,
            "{5}, {T}, Sacrifice this land: Create a 3/4 colorless Gargoyle artifact creature token with flying.",
        ),
    ],
    ..oracle::GARGOYLE_CASTLE
};

pub static EXTRA: &[&CardDef] = &[&GARGOYLE];
