use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on up to one target creature you control. Create a Food token." The Food is made even when no
/// creature is chosen (CR 115.6, "up to one"): only an illegal sole target makes the whole spell do nothing (CR 608.2b).
fn the_art_of_tea(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    tokens::create_a_food_token(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL.between(0, 1)], the_art_of_tea), ..oracle::THE_ART_OF_TEA };
