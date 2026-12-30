use cantrip_api::*;
use cantrip_mechanics::{replacements, targets};
use cantrip_oracle as oracle;

/// "If a creature dealt damage by enchanted creature this turn would die" (CR 303.4b, 614.1a, 700.4): the creature this Aura
/// enchants as the other would die, damage it dealt before it was enchanted included.
fn creature_dealt_damage_by_enchanted_would_die(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    q.attached_to(asker.source).is_some_and(|enchanted| replacements::creature_dealt_damage_by_would_die(q, enchanted, proposal))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        creature_dealt_damage_by_enchanted_would_die,
        replacements::exile_instead_apply,
        "exiles a creature dealt damage by enchanted creature this turn instead of letting it die",
    )],
    ..oracle::KUMANOS_BLESSING
};
