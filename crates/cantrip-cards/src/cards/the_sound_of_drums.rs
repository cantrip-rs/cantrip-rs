use cantrip_api::*;
use cantrip_mechanics::{attach, effects, replacements, targets};
use cantrip_oracle as oracle;

/// "If enchanted creature would deal combat damage to a permanent or player" (CR 614.1a, 510.2): the Aura's creature's combat
/// damage, to anything. Damage of another source, and damage the creature deals outside combat, is not doubled; zero damage
/// is nothing to double (CR 120.8).
fn enchanted_creature_would_deal_combat_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat && d.amount > 0 && q.attached_to(asker.source) == Some(d.source))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    replacements: &[replacement(
        ReplacementKind::Damage,
        enchanted_creature_would_deal_combat_damage,
        replacements::double_that_damage,
        "If enchanted creature would deal combat damage to a permanent or player, it deals double that damage instead.",
    )],
    goads: &[attach::attached_to_it],
    // It functions only in its owner's graveyard (CR 113.6m).
    abilities: &[ability(cost("{2}{R}"), effects::return_this_to_hand, "{2}{R}: Return this card from your graveyard to your hand.").from(ZoneKind::Graveyard)],
    ..oracle::THE_SOUND_OF_DRUMS
};
