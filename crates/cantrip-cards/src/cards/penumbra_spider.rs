use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/4 black Spider creature token with reach that Penumbra Spider makes when it dies (CR 111.4, 702.17).
pub static BLACK_SPIDER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Reach]),
    text: "Reach",
    ..token!(Spider)
};

/// "When this creature dies, create a 2/4 black Spider creature token with reach" (CR 111.1, 111.4): under the controller it had
/// as it died.
fn create_a_black_spider(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BLACK_SPIDER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_black_spider,
        "When this creature dies, create a 2/4 black Spider creature token with reach.",
    )],
    ..oracle::PENUMBRA_SPIDER
};

pub static EXTRA: &[&CardDef] = &[&BLACK_SPIDER];
