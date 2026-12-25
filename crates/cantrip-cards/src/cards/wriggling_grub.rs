use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, create two 1/1 black and green Worm creature tokens." (CR 603.6c, 111.1): two tokens for the
/// player who controlled the creature as it died, made as the ability resolves.
fn create_two_worms(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BLACK_AND_GREEN_WORM, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        create_two_worms,
        "When this creature dies, create two 1/1 black and green Worm creature tokens.",
    )],
    ..oracle::WRIGGLING_GRUB
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLACK_AND_GREEN_WORM];
