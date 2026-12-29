use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target colorless spell." (CR 115.1, 105.2): a spell on the stack with no color (an artifact with no color is one).
fn colorless_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.is_empty())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(colorless_spell)], effects::counter_first_target), ..oracle::CEREMONIOUS_REJECTION };
