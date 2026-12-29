use cantrip_api::*;
use cantrip_mechanics::replacements::{CREATURE_EXILED_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "Smite the Deathless deals 3 damage to target creature. That creature loses indestructible until end of turn. If that creature
/// would die this turn, exile it instead." (CR 120.3, 611.2a, 613.1f, 614.1a): the last two sentences are about the target, so
/// they apply even if it is dealt no damage (the 2023-06-16 rulings).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    damage_target(g, item, 0, 3);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::EndOfTurn);
    g.end_sentence();
    exile_if_it_would_die(g, item, 0, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If that creature would die this turn, exile it instead.")],
    ..oracle::SMITE_THE_DEATHLESS
};
