use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Roll a d20. You create a number of 1/1 blue Faerie Dragon creature tokens with flying equal to the result." (CR 706.2,
/// 111.1): the result once any modifier applies, all the tokens made in one event; a result below zero makes none
/// (CR 107.1b).
fn roll_for_faerie_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let result = g.roll_die(item.controller, 20).result;
    tokens::create(g, item.controller, &tokens::FAERIE_DRAGON, result.max(0) as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        roll_for_faerie_dragons,
        "Whenever this creature deals combat damage to a player, roll a d20. You create a number of 1/1 blue Faerie Dragon creature tokens with flying equal to the result.",
    )],
    ..oracle::ANCIENT_GOLD_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE_DRAGON];
