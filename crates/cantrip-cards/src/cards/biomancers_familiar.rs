use cantrip_api::*;
use cantrip_mechanics::{adapt, statics, targets};
use cantrip_oracle as oracle;

/// "Activated abilities of creatures you control cost {2} less to activate. This effect can't reduce the mana in that cost to less than
/// one mana" (CR 601.2f, 602.2b, 118.7): of the generic mana only, together with every other change, a mana ability's cost too. Only a
/// creature on the battlefield is one you control: a cycling cost isn't reduced (the ruling).
fn creature_abilities_cost_two_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match statics::permanent_whose_ability_you_activate(q, source, player, costed) {
        Some(creature) if q.chars(creature).is(CardType::Creature) => CostDelta::less_to_one(2),
        _ => CostDelta::NONE,
    }
}

/// "The next time target creature adapts this turn, it adapts as though it had no +1/+1 counters on it" (CR 701.46a).
fn target_adapts_as_though_no_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    adapt::next_time_as_though_no_counters(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        target_adapts_as_though_no_counters,
        "{T}: The next time target creature adapts this turn, it adapts as though it had no +1/+1 counters on it.",
    )
    .targets(&[targets::CREATURE])],
    cost_changes: &[creature_abilities_cost_two_less],
    ..oracle::BIOMANCERS_FAMILIAR
};
