use cantrip_api::*;
use cantrip_mechanics::{morph, replacements};
use cantrip_oracle as oracle;

/// Veteran Bodyguard's condition, of combat damage only (CR 120.2a).
fn combat_damage_to_you_by_an_unblocked_creature(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat)
        && replacements::damage_to_you_by_an_unblocked_creature_while_this_is_untapped(q, asker, proposal)
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{W}")), "Morph {3}{W}")],
    replacements: &[replacement(ReplacementKind::Damage, combat_damage_to_you_by_an_unblocked_creature, replacements::dealt_to_this_creature_instead,
        "As long as this creature is untapped, all combat damage that would be dealt to you by unblocked creatures is dealt to this creature instead.")],
    ..oracle::WEATHERED_BODYGUARDS
};
