use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonwhite creature" (CR 115.1, 105.2): not white as the layers give it now, a colorless one included. "White" is a word of the
/// spell's text (CR 612.2).
fn nonwhite_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).colors.has(q.words(asker.source).color(Color::White)))
}

/// "Sunlance deals 3 damage to target nonwhite creature." (CR 120.3): the target is judged again as the spell resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonwhite_creature)], effects::damage_first_target::<3>),
    ..oracle::SUNLANCE
};
