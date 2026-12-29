use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature or planeswalker with mana value 3 or less." (CR 115.1, 202.3): the mana value is checked as the spell is
/// cast and again as it resolves (CR 608.2b).
fn creature_or_planeswalker_mv3(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_OR_PLANESWALKER.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.mana_value(id) <= 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_or_planeswalker_mv3)], effects::destroy_first_target),
    ..oracle::ELIMINATE
};
