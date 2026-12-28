use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Clue token, a Food token, and a Treasure token" (CR 111.10): one of each, one instruction and so one event. A Clue
/// made this way is not investigated (the ruling), so nothing that triggers on investigating sees it.
fn create_a_clue_a_food_and_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_one_of_each(g, item, &[&tokens::CLUE, &tokens::FOOD, &tokens::TREASURE])
}

/// "At the beginning of each end step, if you've cast both a creature spell and a noncreature spell this turn" (CR 603.2, 603.4):
/// an intervening if, asked as each end step begins and again as the ability resolves. Both spells count however they ended up (the
/// rulings).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        create_a_clue_a_food_and_a_treasure,
        "At the beginning of each end step, if you've cast both a creature spell and a noncreature spell this turn, create a Clue token, a Food token, and a Treasure token.",
    )
    .condition(history::you_cast_a_creature_and_a_noncreature_spell_this_turn)],
    ..oracle::FAE_OFFERING
};

/// The Clue, Food and Treasure tokens are made by the ability, from the shared definitions.
pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &tokens::FOOD, &tokens::TREASURE];
