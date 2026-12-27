use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +2/+1 until end of turn. Create a Food token." The Food is made whether or not any
/// creature was chosen (CR 115.6, "up to"), and a spell whose every target is illegal does nothing, so no Food either (CR 608.2b).
fn second_breakfast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get::<2, 1>(g, item)?;
    tokens::create_a_food_token(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], second_breakfast), ..oracle::SECOND_BREAKFAST };
