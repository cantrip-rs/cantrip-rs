use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "For each blocking creature, flip a coin. If you win the flip, prevent all combat damage that would be dealt by that
/// creature this turn" (CR 509, 615.1, 611.2a): each creature blocking as the spell resolves, in battlefield order, is flipped
/// in turn; a won flip prevents its combat damage this turn.
fn fighting_chance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blockers: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.is_blocking(id)).collect();
    for creature in blockers {
        if g.flip_coin(item.controller) {
            g.add_effect(
                item.object,
                creature,
                EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All },
                Duration::EndOfTurn,
            );
        }
        g.end_sentence();
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], fighting_chance),
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY
        .text("Prevent all combat damage that would be dealt by that creature this turn.")],
    ..oracle::FIGHTING_CHANCE
};
