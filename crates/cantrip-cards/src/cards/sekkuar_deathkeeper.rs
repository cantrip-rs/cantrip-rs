use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/1 black and red Graveborn creature token with haste (CR 111.4). Only Sek'Kuar makes it, so it is defined here.
pub static GRAVEBORN: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Black).0 | ColorSet::of(Color::Red).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Graveborn)
};

/// "Whenever another nontoken creature you control dies, create a 3/1 black and red Graveborn creature token with haste" (CR 700.4,
/// 603.10a): one token per creature that died under your control, the dead creature not counting for itself (CR 201.5).
fn create_a_graveborn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GRAVEBORN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT,
        create_a_graveborn,
        "Whenever another nontoken creature you control dies, create a 3/1 black and red Graveborn creature token with haste.",
    )],
    ..oracle::SEKKUAR_DEATHKEEPER
};

pub static EXTRA: &[&CardDef] = &[&GRAVEBORN];
