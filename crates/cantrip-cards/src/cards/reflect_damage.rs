use cantrip_api::*;
use cantrip_mechanics::{prevention, replacements};
use cantrip_oracle as oracle;

/// The source is chosen as the spell resolves (CR 609.7a). The effect is of damage to anything, so it is a rule about the source,
/// which it outlives: a source that has left still deals its damage (CR 609.7a, 608.2h).
fn reflect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? {
        let kind = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None };
        g.add_effect(item.object, source, kind, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reflect),
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, replacements::damage_from_chosen_source, replacements::dealt_to_its_sources_controller_instead,
        "the damage is dealt to its source's controller instead")
        .once()
        .text("The next time a source of your choice would deal damage this turn, that damage is dealt to that source's controller instead.")],
    ..oracle::REFLECT_DAMAGE
};
