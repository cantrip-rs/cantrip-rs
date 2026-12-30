use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You lose 1 life and add {B}" (CR 119.3, 106.4). It triggers on a creature entering, not on mana, so it is no mana ability and uses
/// the stack (CR 605.1b).
fn lose_one_life_and_add_black(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_lose_life::<1>(g, item)?;
    g.add_mana(item.controller, Mana::B, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_ENTERS,
        lose_one_life_and_add_black,
        "Whenever a creature enters, you lose 1 life and add {B}.",
    )
    .produces_mana()],
    ..oracle::CARNIVAL_OF_SOULS
};
