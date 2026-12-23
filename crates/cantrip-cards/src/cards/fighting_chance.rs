use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "For each blocking creature, flip a coin. If you win the flip, prevent all combat damage that would be dealt by that
/// creature this turn" (CR 509, 615.1, 611.2a): a coin for each creature blocking as the spell resolves, in battlefield order, all
/// flipped at once (CR 608.2f); each won flip prevents its creature's combat damage this turn.
fn fighting_chance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blockers: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.is_blocking(id)).collect();
    if blockers.is_empty() {
        return Ok(());
    }
    let flips = g.flip_coins(item.controller, blockers.len() as u32);
    g.end_sentence();
    instruction(g, |g| {
        for (&creature, _) in blockers.iter().zip(&flips).filter(|&(_, &won)| won) {
            g.add_effect(
                item.object,
                creature,
                EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All },
                Duration::EndOfTurn,
            );
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], fighting_chance),
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY
        .text("Prevent all combat damage that would be dealt by that creature this turn.")],
    ..oracle::FIGHTING_CHANCE
};
