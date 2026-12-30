use cantrip_api::*;
use cantrip_mechanics::replacements::{damage_target_exiling_what_would_die, CREATURE_EXILED_INSTEAD_OF_DYING};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Red Sun's Zenith deals X damage to any target. If a creature dealt damage this way would die this turn, exile it instead.
/// Shuffle Red Sun's Zenith into its owner's library." (CR 107.3a, 120.3, 701.24a): the card goes to its owner's library after
/// the damage, only if the spell resolves, as Blue Sun's Zenith does; with its target illegal it does not resolve at all (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target_exiling_what_would_die(g, item, 0, u32::from(item.x));
    g.end_sentence();
    g.put_into_library(&[item.object], LibraryPlace::ShuffledIn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    ..oracle::RED_SUNS_ZENITH
};
