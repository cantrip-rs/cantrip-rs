use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 black Harpy creature token with flying (CR 111.4).
pub static HARPY: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Harpy)
};

/// "Create a number of [tokens] equal to your devotion to black" (CR 111.1, 700.5): the devotion as the ability resolves, the color word
/// read through the ability's text (CR 612).
fn create_harpies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = devotion::devotion(g, item.controller, g.words(item.object).color(Color::Black));
    tokens::create(g, item.controller, &HARPY, n)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_harpies,
            "When this creature enters, create a number of 1/1 black Harpy creature tokens with flying equal to your devotion to black.",
        ),
        triggered(triggers::YOUR_UPKEEP, effects::sacrifice_a_creature, "At the beginning of your upkeep, sacrifice a creature."),
    ],
    ..oracle::ABHORRENT_OVERLORD
};

pub static EXTRA: &[&CardDef] = &[&HARPY];
