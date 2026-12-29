use cantrip_api::*;
use cantrip_mechanics::replacements::{CREATURE_EXILED_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{damage_target, history, targets};
use cantrip_oracle as oracle;

/// "Burn from Within deals X damage to any target. If a creature is dealt damage this way, it loses indestructible until end of
/// turn. If that creature would die this turn, exile it instead." (CR 107.3a, 120.3, 613.1f, 614.1a): the creature is read from the
/// damage dealt. With none dealt - it was prevented, or X is 0 (CR 120.8) - it keeps indestructible and dies as usual (the
/// 2016-04-08 ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    damage_target(g, item, 0, u32::from(item.x));
    let mut dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    dealt.retain(|&id| g.chars(id).is(CardType::Creature));
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &dealt {
            g.add_effect(item.object, creature, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    for &creature in &dealt {
        exile_if_it_would_die(g, item, 0, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If that creature would die this turn, exile it instead.")],
    ..oracle::BURN_FROM_WITHIN
};
