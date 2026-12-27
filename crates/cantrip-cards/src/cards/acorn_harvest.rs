use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 green Squirrel creature tokens" (CR 111.1).
fn create_two_squirrels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SQUIRREL, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_two_squirrels),
    ways: &[flashback::way(cost("{1}{G}").and(life(3)), "Flashback\u{2014}{1}{G}, Pay 3 life.")],
    ..oracle::ACORN_HARVEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
