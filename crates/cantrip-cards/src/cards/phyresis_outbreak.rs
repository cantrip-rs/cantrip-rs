use cantrip_api::*;
use cantrip_mechanics::{effects, pump};
use cantrip_oracle as oracle;

/// "Each opponent gets a poison counter. Then each creature your opponents control gets -1/-1 until end of turn for each poison
/// counter its controller has." (CR 122.1f, 611.2a): the counters are given first (CR 608.2c); each creature's -X/-X is read from its
/// controller's counters as this resolves, and poison counters are not changed by the pumps. The pumps are one instruction (CR 613.6).
fn poison_each_opponent_then_shrink_their_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    for &opponent in &opponents {
        g.give_poison(opponent, 1);
    }
    g.end_sentence();
    g.one_instruction(&mut |g| {
        for creature in effects::creatures_on_the_battlefield(g) {
            let controller = g.controller(creature);
            if !opponents.contains(&controller) {
                continue;
            }
            let counters = g.state().player(controller).poison() as i32;
            pump(g, item.object, creature, -counters, -counters);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], poison_each_opponent_then_shrink_their_creatures),
    ..oracle::PHYRESIS_OUTBREAK
};
