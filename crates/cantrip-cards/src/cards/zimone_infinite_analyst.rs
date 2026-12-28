use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "The first spell you cast with {X} in its mana cost each turn costs {1} less to cast for each +1/+1 counter on Zimone"
/// (CR 601.2f, 118.7a): the counters as the total cost is determined, off generic mana only, for Zimone's controller's spells.
fn first_x_spell_costs_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell)
            if player == q.controller(source) && cost_reduction::first_spell_with_x_you_cast_this_turn(q, spell, player) =>
        {
            CostDelta::less(q.obj(source).counters(CounterKind::PlusOne).max(0) as u32)
        }
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[first_x_spell_costs_less],
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_FIRST_SPELL_WITH_X,
        effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 2>,
        "Whenever you cast your first spell with {X} in its mana cost each turn, put two +1/+1 counters on Zimone.",
    )],
    ..oracle::ZIMONE_INFINITE_ANALYST
};
