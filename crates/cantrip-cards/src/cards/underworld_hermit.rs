use cantrip_api::*;
use cantrip_mechanics::{devotion, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Create a number of [tokens] equal to your devotion to black" (CR 111.1, 700.5): the devotion as the ability resolves, the color word
/// read through the ability's text (CR 612).
fn create_squirrels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = devotion::devotion(g, item.controller, g.words(item.object).color(Color::Black));
    tokens::create(g, item.controller, &tokens::SQUIRREL, n)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        create_squirrels,
        "When this creature enters, create a number of 1/1 green Squirrel creature tokens equal to your devotion to black.",
    )],
    ..oracle::UNDERWORLD_HERMIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
