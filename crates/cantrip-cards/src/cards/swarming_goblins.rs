use cantrip_api::*;
use cantrip_mechanics::{roll_table::roll_d20_for_a_number, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, roll a d20." 1—9 one red Goblin, 10—19 two, 20 three. The tokens are made together.
fn roll_for_goblins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = roll_d20_for_a_number(g, item, [1, 2, 3]);
    tokens::create(g, item.controller, &tokens::GOBLIN, count).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, roll_for_goblins, "When this creature enters, roll a d20. 1\u{2014}9 | Create a 1/1 red Goblin creature token. 10\u{2014}19 | Create two of those tokens. 20 | Create three of those tokens.")],
    ..oracle::SWARMING_GOBLINS
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
