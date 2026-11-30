use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Roll a d20. You create a number of Treasure tokens equal to the result." (CR 706.2, 111.10a): the result once any
/// modifier applies, all the Treasures made in one event; a result below zero makes none (CR 107.1b).
fn roll_for_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let result = g.roll_die(item.controller, 20).result;
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, result.max(0) as u32, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        roll_for_treasure,
        "Whenever this creature deals combat damage to a player, roll a d20. You create a number of Treasure tokens equal to the result.",
    )],
    ..oracle::ANCIENT_COPPER_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
