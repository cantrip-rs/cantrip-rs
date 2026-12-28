use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonred creature" (CR 115.1, 105.2): not red as the layers give it now, a colorless one included. "Red" is a word of the
/// spell's text (CR 612.2).
fn nonred_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).colors.has(q.words(asker.source).color(Color::Red)))
}

/// "Strafe deals 3 damage to target nonred creature." (CR 120.3): the target is judged again as the spell resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonred_creature)], effects::damage_first_target::<3>),
    ..oracle::STRAFE
};
