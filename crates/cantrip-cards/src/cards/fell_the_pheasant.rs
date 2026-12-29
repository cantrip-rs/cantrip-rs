use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Fell the Pheasant deals 5 damage to target creature with flying. Create a Food token." Its one target illegal on resolution
/// makes the whole spell do nothing (CR 608.2b), so no Food is made either.
fn fell_the_pheasant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<5>(g, item)?;
    tokens::create_a_food_token(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_WITH_FLYING], fell_the_pheasant), ..oracle::FELL_THE_PHEASANT };
