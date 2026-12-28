use cantrip_api::*;
use cantrip_mechanics::{choose, players, select, triggers};
use cantrip_oracle as oracle;

/// "Starting with you, each player may choose an artifact or enchantment you don't control. Destroy each permanent chosen this
/// way." (CR 101.4, 608.2d, 701.8): in turn order from "you", this ability's controller, who is the "you" of "you don't
/// control" for every chooser; nothing is targeted. All that was chosen is destroyed at once.
fn each_player_chooses_then_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let order: Vec<PlayerId> = g.state().turn_order_from(you).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let offered: Vec<ObjectId> = g
            .state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| g.controller(id) != you && (g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Enchantment)))
            .collect();
        let picked = choose::select(g, player, item.object, Purpose::Destroy, offered, select::cards(select::up_to(1)).called("artifact or enchantment"))?;
        chosen.extend(picked);
        Ok(())
    })?;
    chosen.sort_unstable();
    chosen.dedup();
    g.destroy_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_player_chooses_then_destroy,
        "When this creature enters, starting with you, each player may choose an artifact or enchantment you don't control. Destroy each permanent chosen this way.",
    )],
    ..oracle::DRUID_OF_PURIFICATION
};
