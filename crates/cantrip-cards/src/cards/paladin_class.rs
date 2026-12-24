use cantrip_api::*;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{class, effects, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Spells your opponents cast during your turn cost {1} more to cast" (CR 601.2f): a spell another player casts while
/// the Class's controller is the active player (CR 102.1) costs one more.
fn tax_opponents_during_your_turn(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(_) if player != q.controller(source) && q.controller(source) == q.state().turn.active => CostDelta::more(1),
        _ => CostDelta::NONE,
    }
}

/// "Whenever you attack, until end of turn, target attacking creature gets +1/+1 for each other attacking creature and gains
/// double strike" (CR 508.1, 702.4, 611.2a): the target's +1/+1 counts the other attackers as the ability resolves (CR 608.2h),
/// and the double strike goes to the same target (`effects::target_gains_double_strike`).
fn pump_and_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = targets::object(g, item, 0) else { return Ok(()) };
    let others = g.state().attackers.iter().filter(|a| a.id != attacker).count() as i32;
    // One instruction (`Game::one_instruction`): "gets +1/+1 ... and gains double strike" is one sentence joined by "and".
    g.one_instruction(&mut |g| {
        if others > 0 {
            pump(g, item.object, attacker, others, others);
        }
        effects::target_gains_double_strike(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        class::level_two("{2}{W}", "{2}{W}: Level 2"),
        class::level_three("{4}{W}", "{4}{W}: Level 3"),
        triggered(triggers::YOU_ATTACK, pump_and_double_strike, "Whenever you attack, until end of turn, target attacking creature gets +1/+1 for each other attacking creature and gains double strike.")
            .targets(&[targets::ATTACKING_CREATURE])
            .only_if(class::level_at_least::<3>),
    ],
    statics: &[static_ability(Layer::PtModify, class::your_creatures_at_level::<2>, plus_pt::<1, 1>, "Creatures you control get +1/+1.")],
    cost_changes: &[tax_opponents_during_your_turn],
    ..oracle::PALADIN_CLASS
};
