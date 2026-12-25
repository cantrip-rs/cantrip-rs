use cantrip_api::*;
use cantrip_mechanics::next_creature_counter::{enters_with_x_counters, replace_how_the_spell_enters, spell_enters};
use cantrip_mechanics::{parley::reveal_top_cards, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. This creature enters with X +1/+1 counters on it, where X is the total
/// mana value of all cards revealed this way." (CR 701.20a, 614.1c, 202.3): X is worked out as the trigger resolves, and the
/// replacement effect it makes is about this spell alone, applied as it becomes a permanent (CR 614.12).
fn reveal_for_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x: u32 = reveal_top_cards(g).into_iter().map(|card| g.mana_value(card)).sum();
    replace_how_the_spell_enters(g, item, item.object, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CAST_THIS_SPELL,
        reveal_for_counters,
        "When you cast this spell, each player reveals the top card of their library. This creature enters with X +1/+1 counters on it, where X is the total mana value of all cards revealed this way.",
    )],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        spell_enters,
        enters_with_x_counters,
        "enters with X +1/+1 counters",
    )
    .text("This creature enters with X +1/+1 counters on it, where X is the total mana value of all cards revealed this way.")],
    ..oracle::NAYA_SOULBEAST
};
