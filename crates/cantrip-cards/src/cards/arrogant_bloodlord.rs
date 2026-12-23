use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks or becomes blocked by a creature with power 1 or less" (CR 603.2): the other creature in the
/// block has power 1 or less as the block happens (CR 509.3b, 509.3d).
fn blocks_or_becomes_blocked_by_power_one_or_less(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = triggers::other_creature_in_block_with_this(q, asker.source, event)?;
    if matches!(q.chars(other).power, Some(power) if power <= 1) { Fired::PLAIN } else { None }
}

/// "Destroy this creature at end of combat" (CR 511.2, 603.7a), the delayed ability this card's trigger sets up about itself.
const DESTROY_THIS_AT_END_OF_COMBAT: AbilityDef = delayed::destroy_that_at_end_of_combat("Destroy this creature at end of combat.");

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, blocks_or_becomes_blocked_by_power_one_or_less),
        delayed::at_end_of_combat_about_this,
        "Whenever this creature blocks or becomes blocked by a creature with power 1 or less, destroy this creature at end of combat.",
    )],
    delayed: &[DESTROY_THIS_AT_END_OF_COMBAT],
    ..oracle::ARROGANT_BLOODLORD
};
