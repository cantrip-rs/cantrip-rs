use cantrip_api::*;
use cantrip_mechanics::{roll_table::roll_d20_for_a_number, tokens, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, roll a d20." 1—9 one Treasure, 10—19 two, 20 three.
fn roll_for_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = roll_d20_for_a_number(g, item, [1, 2, 3]);
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, count, false).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, roll_for_treasures, "Whenever this creature attacks, roll a d20. 1\u{2014}9 | Create a Treasure token. 10\u{2014}19 | Create two Treasure tokens. 20 | Create three Treasure tokens.")],
    ..oracle::HOARDING_OGRE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
