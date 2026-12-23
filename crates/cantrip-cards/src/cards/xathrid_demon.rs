use cantrip_api::*;
use cantrip_mechanics::{effects, history, select, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Sacrifice a creature other than this creature, then each opponent loses life equal to the sacrificed creature's power. If you
/// can't sacrifice a creature, tap this creature and you lose 7 life." (CR 701.21a, 119.3, 608.2h): the controller chooses among
/// their other creatures. The power is the one the creature last had on the battlefield, and one of 0 or less costs no life
/// (CR 107.1b).
fn sacrifice_a_creature_then_each_opponent_loses_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let others = select::another_creature_permanents(select::as_many_as_can(1));
    let sacrificed = effects::may_sacrifice(g, you, item.object, others)?;
    if let Some(&creature) = sacrificed.objects().first() {
        let power = history::power_of_sacrificed_permanent(g, creature);
        g.each_opponent_loses_life(you, power);
    } else {
        g.tap(item.object);
        g.lose_life(you, 7);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        sacrifice_a_creature_then_each_opponent_loses_its_power,
        "At the beginning of your upkeep, sacrifice a creature other than this creature, then each opponent loses life equal to the sacrificed creature's power. If you can't sacrifice a creature, tap this creature and you lose 7 life.",
    )],
    ..oracle::XATHRID_DEMON
};
