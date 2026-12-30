use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target multicolored creature or multicolored enchantment" (CR 105.2b, 115.1): a creature or enchantment on the battlefield of two
/// or more colors.
fn multicolored_creature_or_enchantment(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::creature_filter(q, asker, t) || (targets::ENCHANTMENT.filter)(q, asker, t))
        && matches!(t, Target::Object(id) if q.chars(id).colors.0.count_ones() >= 2)
}

/// "Exile target multicolored creature or multicolored enchantment."
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(multicolored_creature_or_enchantment)], effects::exile_first_target),
    ..oracle::RADIANT_PURGE
};
