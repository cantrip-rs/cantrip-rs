use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets, tokens};
use cantrip_oracle as oracle;

/// "Return target nonland permanent to its owner's hand. Draw a card." (CR 400.3, 121.1)
///
/// "Adamant — If at least three blue mana was spent to cast this spell, create a Food token." (CR 207.2c). With the target illegal the spell
/// does not resolve: no card, no Food (CR 608.2b).
fn return_draw_then_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    effects::draw(g, item, 1)?;
    if spent::three::<{ Mana::U as u8 }>(g, item.object) {
        tokens::create_a_food_token(g, item)?;
    }
    Ok(())
}

/// "Create a Food token" (CR 111.10b): the token is a card of its own.
pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::NONLAND_PERMANENT], return_draw_then_food), ..oracle::TURN_INTO_A_PUMPKIN };
