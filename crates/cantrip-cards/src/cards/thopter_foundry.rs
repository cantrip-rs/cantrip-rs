use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

fn make_thopter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::THOPTER_BLUE, 1)?;
    g.gain_life(item.controller, 1);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER_BLUE];

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(sacrifice(1, targets::filters::nontoken_artifact)), make_thopter, "{1}, Sacrifice a nontoken artifact: Create a 1/1 blue Thopter artifact creature token with flying. You gain 1 life.")],
    ..oracle::THOPTER_FOUNDRY
};
