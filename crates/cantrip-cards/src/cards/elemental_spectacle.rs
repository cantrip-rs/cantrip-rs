use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, tokens, vivid};
use cantrip_oracle as oracle;

/// "Vivid - Create a number of 5/5 red and green Elemental creature tokens equal to the number of colors among permanents you
/// control. Then you gain life equal to the number of creatures you control." (CR 111.1, 608.2c, 608.2h): the colors are counted
/// before any token is made, the creatures after they have arrived.
fn spectacle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = vivid::count(g, item.controller);
    tokens::create(g, item.controller, &tokens::ELEMENTAL_5_5_RED_GREEN, u32::from(colors))?;
    g.end_sentence();
    let creatures = creatures_you_control(g, item.controller);
    effects::gain_life(g, item, creatures as i32)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], spectacle), ..oracle::ELEMENTAL_SPECTACLE };

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_5_5_RED_GREEN];
