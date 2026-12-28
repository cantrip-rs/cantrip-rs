use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target monocolored creature" (CR 115.1, 105.2a): a creature that is exactly one color; a colorless one is not monocolored.
fn monocolored_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.is_monocolored())
}

/// "Destroy target monocolored creature." (CR 701.8a, 105.2a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(monocolored_creature)], effects::destroy_first_target),
    ..oracle::ULTIMATE_PRICE
};
