use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may have this creature deal damage equal to the number of +1/+1 counters on it to target player or planeswalker" (CR 608.2d,
/// 608.2h, 120.3): the counters are counted as the ability resolves, or as Goblin Razerunners last had them if it has left.
fn may_deal_damage_for_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::PlusOne).max(0) as u32;
    effects::may_have_this_deal_damage_to_target(g, item, counters)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}").and(sacrifice(1, targets::filters::land)), effects::plus_one_counter_on_this, "{1}{R}, Sacrifice a land: Put a +1/+1 counter on this creature."),
        triggered(
            triggers::YOUR_END_STEP,
            may_deal_damage_for_its_counters,
            "At the beginning of your end step, you may have this creature deal damage equal to the number of +1/+1 counters on it to target player or planeswalker.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::GOBLIN_RAZERUNNERS
};
