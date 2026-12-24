use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 6/6 black Wurm creature token with trample that Penumbra Wurm makes when it dies (CR 111.4, 702.19).
pub static BLACK_WURM: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(6),
    toughness: Some(6),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Wurm)
};

/// "When this creature dies, create a 6/6 black Wurm creature token with trample" (CR 111.1, 111.4): under the controller it had
/// as it died.
fn create_a_black_wurm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BLACK_WURM, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_black_wurm,
        "When this creature dies, create a 6/6 black Wurm creature token with trample.",
    )],
    ..oracle::PENUMBRA_WURM
};

pub static EXTRA: &[&CardDef] = &[&BLACK_WURM];
