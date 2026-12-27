use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, devoid, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "Up to one target permanent or opponent" (CR 115.1): with or without counters, whoever controls the permanent.
fn permanent_or_opponent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    match t {
        Target::Object(id) => targets::permanent(q, id),
        _ => (targets::OPPONENT.filter)(q, asker, t),
    }
}

/// "Remove all counters from up to one target permanent or opponent. The next spell you cast this turn costs {1} less to cast for each
/// counter removed this way." (CR 122.1, 611.2a, 118.7a): every kind comes off, and the number removed is fixed now.
fn remove_all_counters_for_a_cheaper_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut removed = 0;
    if let Some(permanent) = targets::object(g, item, 0) {
        for kind in CounterKind::ALL {
            removed += g.remove_counters(permanent, kind, i32::MAX).max(0) as u32;
        }
    } else if let Some(player) = targets::player(g, item, 0) {
        for kind in PlayerCounter::ALL {
            let has = kind.on(g.state().player(player));
            removed += g.remove_player_counters(player, kind, has);
        }
    }
    g.end_sentence();
    g.spells_cost_this_turn_by(item, item.controller, 0, removed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        CAST_THIS_SPELL,
        remove_all_counters_for_a_cheaper_spell,
        "When you cast this spell, remove all counters from up to one target permanent or opponent. The next spell you cast this turn costs {1} less to cast for each counter removed this way.",
    )
    .targets(&[up_to_one(permanent_or_opponent)])],
    lasting_cost_changes: &[LastingCostChange {
        text: "The next spell you cast this turn costs {1} less to cast for each counter removed.",
        change: cost_reduction::spells_cost_less_by_the_number_fixed,
        next: Some(|_, _| true),
    }],
    ..oracle::MUTATED_CULTIST
};
