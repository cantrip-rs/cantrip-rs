use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

fn create_a_spider(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPIDER_2_1_REACH_MENACE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        create_a_spider,
        "Whenever this creature deals combat damage to a player, create a 2/1 black Spider creature token with reach and menace.",
    )],
    ..oracle::DRIDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIDER_2_1_REACH_MENACE];
