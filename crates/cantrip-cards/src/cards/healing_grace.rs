use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 3 damage that would be dealt to any target this turn by a source of your choice. You gain 3 life" (CR 615.7, 609.7a):
/// the source is chosen as the spell resolves, and the effect is about that source - a permanent spell and the permanent it becomes alike -
/// and the target its damage would be dealt to. With its one target no longer legal the spell doesn't resolve, so no life
/// is gained either (CR 608.2b).
fn prevent_next_three_from_a_chosen_source(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let target = g.state().target(item, 0);
    if let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? {
        g.add_effect(
            item.object,
            source,
            EffectKind::Prevention { card: item.ability.card, index: 0, to: target, shield: Shield::Next(3) },
            Duration::EndOfTurn,
        );
    }
    g.gain_life(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], prevent_next_three_from_a_chosen_source),
    granted_preventions: &[prevention::FROM_CHOSEN_SOURCE.text("Prevent the next 3 damage that would be dealt to any target this turn by a source of your choice.")],
    ..oracle::HEALING_GRACE
};
