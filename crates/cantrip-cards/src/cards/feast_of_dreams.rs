use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target enchanted creature or enchantment creature" (CR 115.1, 303.4b): a creature that has an Aura attached to it, or a creature
/// that is also an enchantment.
fn enchanted_creature_or_enchantment_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && {
        let c = q.chars(id);
        c.is(CardType::Creature) && (targets::is_enchanted(q, id) || c.is(CardType::Enchantment))
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(enchanted_creature_or_enchantment_creature)], effects::destroy_first_target),
    ..oracle::FEAST_OF_DREAMS
};
