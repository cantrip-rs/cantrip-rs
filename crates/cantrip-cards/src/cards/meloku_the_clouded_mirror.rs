use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 blue Illusion creature token with flying" (CR 111.1): one token under the ability's controller, after the cost
/// {1} and the return of a land you control have been paid (CR 118.8).
fn create_a_flying_illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ILLUSION_1_1_BLUE_FLYING, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(return_to_hand(1, targets::filters::land)),
        create_a_flying_illusion,
        "{1}, Return a land you control to its owner's hand: Create a 1/1 blue Illusion creature token with flying.",
    )],
    ..oracle::MELOKU_THE_CLOUDED_MIRROR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ILLUSION_1_1_BLUE_FLYING];
