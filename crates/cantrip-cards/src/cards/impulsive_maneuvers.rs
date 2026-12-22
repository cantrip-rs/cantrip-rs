use cantrip_api::*;
use cantrip_mechanics::{prevention, replacements};
use cantrip_oracle as oracle;

/// "Whenever a creature attacks": anyone's, one trigger for each creature declared as an attacker (CR 508.3a), about that creature.
fn a_creature_attacks(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// Either effect waits for the attacker's next combat damage this turn and is used up by all of it that is dealt at once
/// (CR 614.1a, 615.8).
fn flip_for_its_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    let card = item.ability.card;
    let kind = if won {
        EffectKind::Replacement { card, index: 0, to: Target::None, into: Target::None, value: 0 }
    } else {
        EffectKind::Prevention { card, index: 0, to: Target::None, shield: Shield::NextTime }
    };
    g.add_effect(item.object, attacker, kind, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when(EventMask::ATTACKS, a_creature_attacks), flip_for_its_damage,
        "Whenever a creature attacks, flip a coin. If you win the flip, the next time that creature would deal combat damage this turn, it deals double that damage instead. If you lose the flip, the next time that creature would deal combat damage this turn, prevent that damage.")],
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, replacements::combat_damage_dealt_by_it, replacements::it_deals_double_that_damage,
        "deals double that damage instead")
        .once()
        .text("If you win the flip, the next time that creature would deal combat damage this turn, it deals double that damage instead.")],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY
        .text("If you lose the flip, the next time that creature would deal combat damage this turn, prevent that damage.")],
    ..oracle::IMPULSIVE_MANEUVERS
};
