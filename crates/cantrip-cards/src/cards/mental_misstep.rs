use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target spell with mana value 1" (CR 115.1, 202.3): a spell on the stack whose mana value is exactly 1, asked of the
/// spell as it is (an {X} counts as the value chosen for it, CR 202.3e; a Phyrexian symbol counts 1 however it was paid,
/// CR 202.3g). Asked as the spell is cast and again as it resolves (CR 608.2b).
fn one_drop_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.mana_value(id) == 1)
}

/// The {U/P} of its mana cost is the engine's Phyrexian mana (CR 107.4f), paid with {U} or 2 life as the cost is chosen.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(one_drop_spell)], effects::counter_first_target),
    ..oracle::MENTAL_MISSTEP
};
