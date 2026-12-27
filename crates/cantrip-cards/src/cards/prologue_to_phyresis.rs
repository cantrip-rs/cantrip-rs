use cantrip_api::*;
use cantrip_mechanics::{effects, poison};
use cantrip_oracle as oracle;

/// "Each opponent gets a poison counter. Draw a card." (CR 608.2c, 121.1): in that order, both of the spell's controller.
fn poison_each_opponent_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    poison::each_opponent_gets(g, item.controller, 1);
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], poison_each_opponent_and_draw),
    ..oracle::PROLOGUE_TO_PHYRESIS
};
