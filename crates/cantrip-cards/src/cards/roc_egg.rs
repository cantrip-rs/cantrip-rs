use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/3 white Bird creature token with flying that Roc Egg makes when it dies (CR 111.4, 702.9).
pub static ROC_BIRD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Bird)
};

/// "When this creature dies, create a 3/3 white Bird creature token with flying" (CR 111.1): under the controller it had as it died.
fn create_a_roc_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ROC_BIRD, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_roc_bird,
        "When this creature dies, create a 3/3 white Bird creature token with flying.",
    )],
    ..oracle::ROC_EGG
};

pub static EXTRA: &[&CardDef] = &[&ROC_BIRD];
