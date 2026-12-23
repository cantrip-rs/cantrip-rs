use cantrip_api::*;
use cantrip_mechanics::{choose, counters, goad, players, select, triggers};
use cantrip_oracle as oracle;

/// "Each player may put two +1/+1 counters on a creature they control. Goad each creature that had counters put on it this
/// way" (CR 101.4, 608.2c). Each player in turn order from this creature's controller chooses up to one creature they control,
/// none being a choice too, knowing what the players before them chose; one that can't have the counters put on it is no choice
/// (CR 614.17b). Then each player puts the counters on their own creature, all
/// at once (CR 122.6), and those that got any are goaded by this creature's controller (CR 701.15b).
fn counters_then_goad_chosen_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    let mut puts = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let creatures: Vec<ObjectId> = g
            .state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| {
                g.controller(id) == player
                    && g.chars(id).is(CardType::Creature)
                    && !g.counters_banned(id, player, CounterKind::PlusOne)
            })
            .collect();
        let picked = choose::select(
            g,
            player,
            item.object,
            Purpose::PutCounters(CounterKind::PlusOne, 2),
            creatures,
            select::cards(select::up_to(1)).called("creature"),
        )?;
        puts.extend(picked.first().map(|&creature| (player, creature, CounterKind::PlusOne, 2)));
        Ok(())
    })?;
    let grown = counters::put_and_say_on_which(g, &puts);
    goad::goad_each(g, item, &grown);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        counters_then_goad_chosen_creatures,
        "At the beginning of your end step, each player may put two +1/+1 counters on a creature they control. Goad each creature that had counters put on it this way. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)",
    )],
    ..oracle::AGITATOR_ANT
};
