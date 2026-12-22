use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 white Kithkin Soldier creature token (CR 111.1) that Cenn's Enlistment makes.
pub static KITHKIN_SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Kithkin Soldier)
};

/// "Create two 1/1 white Kithkin Soldier creature tokens" (CR 111.1, 111.2).
fn create_two_kithkin_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KITHKIN_SOLDIER, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Retrace]),
    spell: spell(&[], create_two_kithkin_soldiers),
    ..oracle::CENNS_ENLISTMENT
};

pub static EXTRA: &[&CardDef] = &[&KITHKIN_SOLDIER];
