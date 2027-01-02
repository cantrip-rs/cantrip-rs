use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::YOU_DRAW_YOUR_SECOND_CARD};
use cantrip_oracle as oracle;

/// "Create two 1/1 black Rat creature tokens" (CR 111.1, 701.7a): both made together.
fn create_two_rats(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RAT, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOU_DRAW_YOUR_SECOND_CARD, create_two_rats, "Whenever you draw your second card each turn, create two 1/1 black Rat creature tokens.")],
    ..oracle::MAD_RATTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::RAT];
