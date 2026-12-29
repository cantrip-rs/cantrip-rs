use cantrip_api::*;
use cantrip_mechanics::{devotion, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Create a number of [tokens] equal to your devotion to white" (CR 111.1, 700.5): the devotion as the ability resolves, the color word
/// read through the ability's text (CR 612).
fn create_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = devotion::devotion(g, item.controller, g.words(item.object).color(Color::White));
    tokens::create(g, item.controller, &tokens::SOLDIER, n)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        create_soldiers,
        "When this creature enters, create a number of 1/1 white Soldier creature tokens equal to your devotion to white.",
    )],
    ..oracle::EVANGEL_OF_HELIOD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
