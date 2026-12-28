use cantrip_api::*;
use cantrip_mechanics::{choose, effects, tokens};
use cantrip_oracle as oracle;

/// "Roll two d12 and choose one result. Reckless Endeavor deals damage equal to that result to each creature. Then create a number of
/// Treasure tokens equal to the other result." (CR 706.2, 608.2d, 120.2): the two dice are one roll. Two results that are the same leave nothing to choose.
fn roll_and_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let results: Vec<u32> = g.roll_dice(you, 12, 2).iter().map(|roll| roll.result.max(0) as u32).collect();
    let (higher, lower) = (results[0].max(results[1]), results[0].min(results[1]));
    let deal_the_higher = higher == lower || choose::option(g, you, item.object, item.ability.card, 0..2)? == 0;
    let (damage, treasures) = if deal_the_higher { (higher, lower) } else { (lower, higher) };
    g.end_sentence();
    effects::damage_each_creature(g, item, damage);
    g.end_sentence();
    tokens::create(g, you, &tokens::TREASURE, treasures)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["Deal damage equal to the higher result", "Deal damage equal to the lower result"],
    spell: spell(&[], roll_and_choose),
    ..oracle::RECKLESS_ENDEAVOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
