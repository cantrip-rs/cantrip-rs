use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, put two descent counters on this enchantment. Then each player creates X Treasure tokens and
/// this enchantment deals X damage to each player, where X is the number of descent counters on this enchantment." (CR 122.1, 111.10a,
/// 120.3). X is read once, after the counters are put on; if the enchantment has left the battlefield, no counters are put on it and X is
/// the number it had as it last was there (CR 608.2h). The Treasures are made together, and so is the damage dealt (CR 101.4).
fn put_descent_counters_then_treasures_and_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Descent, 2);
    let x = g.obj(item.object).counters(CounterKind::Descent).max(0) as u32;
    tokens::each_player_creates(g, &tokens::TREASURE, x)?;
    let hits: Vec<(ObjectId, Target, u32)> = g.state().apnap().map(|player| (item.object, Target::Player(player), x)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        put_descent_counters_then_treasures_and_damage,
        "At the beginning of your upkeep, put two descent counters on this enchantment. Then each player creates X Treasure tokens and this enchantment deals X damage to each player, where X is the number of descent counters on this enchantment.",
    )],
    ..oracle::DESCENT_INTO_AVERNUS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
