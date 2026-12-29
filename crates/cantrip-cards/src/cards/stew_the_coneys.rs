use cantrip_api::*;
use cantrip_mechanics::{fight, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to target creature you don't control. Create a Food token."
/// The damage is dealt only if both targets are still legal (CR 608.2b, the 2020-09-25 ruling for Tail Slash); the Food is a
/// separate instruction, so it is made whenever the spell resolves, even if one of its targets has become illegal.
fn stew_the_coneys(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::first_target_bites_second(g, item)?;
    tokens::create_a_food_token(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], stew_the_coneys),
    ..oracle::STEW_THE_CONEYS
};
