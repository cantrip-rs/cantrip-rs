use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, vanishing};
use cantrip_oracle as oracle;

/// "Untap all creatures, then those creatures phase out until this enchantment leaves the battlefield. Put a time counter on
/// this enchantment for each creature that phased out this way." (CR 610.4, 702.26b): everyone's, together. If it has already
/// left the battlefield they are only untapped (CR 610.4c).
fn untap_and_phase_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    g.untap_together(&creatures);
    let phased_out = g.phase_out_all_until_leaves(&creatures, item.object);
    g.end_sentence();
    g.add_counters(item.object, CounterKind::Time, phased_out.len() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            untap_and_phase_out,
            "When this enchantment enters, untap all creatures, then those creatures phase out until this enchantment leaves the battlefield. Put a time counter on this enchantment for each creature that phased out this way.",
        ),
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
    ],
    ..oracle::OUT_OF_TIME
};
