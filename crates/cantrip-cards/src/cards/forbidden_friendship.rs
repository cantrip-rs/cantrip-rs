use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 red Dinosaur creature token with haste (CR 111.4).
pub static DINOSAUR_WITH_HASTE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Dinosaur)
};

/// "Create a 1/1 red Dinosaur creature token with haste and a 1/1 white Human Soldier creature token." (CR 111.1): made together.
fn create_both(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_one_of_each(g, item, &[&DINOSAUR_WITH_HASTE, &tokens::HUMAN_SOLDIER])
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_both), ..oracle::FORBIDDEN_FRIENDSHIP };

pub static EXTRA: &[&CardDef] = &[&DINOSAUR_WITH_HASTE, &tokens::HUMAN_SOLDIER];
