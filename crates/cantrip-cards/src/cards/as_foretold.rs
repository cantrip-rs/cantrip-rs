use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Once each turn, you may pay {0} rather than pay the mana cost for a spell you cast with mana value X or less, where X is the
/// number of time counters on this enchantment": an alternative cost (CR 118.9, 601.2b) for any spell its controller casts from
/// any zone whose mana value is at most the time counters on this enchantment as the cast happens. The once is this
/// enchantment's own (`history::permission_used_this_turn`): another As Foretold, or this one come back as a new object, has its
/// own (CR 400.7). The count is read when the cast is asked, so a spell with more mana value than the counters is not affected.
fn once_each_turn_spell_with_mana_value_at_most_time_counters(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    let time_counters = q.obj(asker.source).counters(CounterKind::Time).max(0) as u32;
    player == asker.controller && q.mana_value(spell) <= time_counters && !history::permission_used_this_turn(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::counters_on_self::<{ CounterKind::Time as usize }, 1>,
        "At the beginning of your upkeep, put a time counter on this enchantment.",
    )],
    spell_alternatives: &[SpellAlternative {
        text: "Once each turn, you may pay {0} rather than pay the mana cost for a spell you cast with mana value X or less, where X is the number of time counters on this enchantment.",
        applies: once_each_turn_spell_with_mana_value_at_most_time_counters,
        cost: InsteadOfManaCost::Mana(ManaCost::ZERO),
        flash: false,
        ..SpellAlternative::PLAIN
    }],
    ..oracle::AS_FORETOLD
};
