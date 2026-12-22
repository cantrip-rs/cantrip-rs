use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player draws two cards and loses 2 life." (CR 121.1, 119.3)
///
/// "Adamant — If at least three black mana was spent to cast this spell, create a Food token." (CR 207.2c): its controller makes it, whoever
/// was the target. With the target illegal the spell does not resolve, and there is no Food (CR 608.2b).
fn target_draws_two_then_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws_and_loses_life::<2, 2>(g, item)?;
    if spent::three::<{ Mana::B as u8 }>(g, item.object) {
        tokens::create_a_food_token(g, item)?;
    }
    Ok(())
}

/// "Create a Food token" (CR 111.10b): the token is a card of its own.
pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], target_draws_two_then_food), ..oracle::FOREBODING_FRUIT };
