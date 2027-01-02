use cantrip_api::*;
use cantrip_mechanics::{effects, raid, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature and create a Food token." (CR 122.1, 111.10): with its one target illegal the ability
/// doesn't resolve and no Food is made (CR 608.2b, the 2026-01-27 ruling).
fn counter_and_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    tokens::create_a_food_token(g, item)
}

/// Trample is a core keyword. "Partner—Character select" (CR 702.124) only lets a deck have two commanders: it does nothing in
/// play. "Raid (the Fridge)" is an ability word's label (CR 207.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_SECOND_MAIN_PHASE,
        counter_and_food,
        "Raid (the Fridge) \u{2014} At the beginning of your second main phase, if you attacked this turn, put a +1/+1 counter on target creature and create a Food token.",
    )
    .condition(raid::you_attacked_this_turn)
    .targets(&[targets::CREATURE])],
    ..oracle::MICHELANGELO_THE_HEART
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
