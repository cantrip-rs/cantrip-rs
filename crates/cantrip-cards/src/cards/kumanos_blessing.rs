use cantrip_api::*;
use cantrip_mechanics::{history, replacements, targets};
use cantrip_oracle as oracle;

/// "If a creature dealt damage by enchanted creature this turn would die" (CR 303.4b, 614.1a, 700.4): the creature this Aura
/// enchants as the other would die, damage it dealt before it was enchanted included.
fn creature_dealt_damage_by_enchanted_would_die(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Some(enchanted) = q.attached_to(asker.source) else { return false };
    matches!(proposal, Proposal::ZoneChange(z)
        if z.from.is(ZoneKind::Battlefield)
            && z.to.is(ZoneKind::Graveyard)
            && q.chars(z.object).is(CardType::Creature)
            && history::was_dealt_damage_by_this_turn(q.history(), z.object, enchanted))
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
