use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Spirit or Arcane spell" (CR 115.1, 205.3): a spell on the stack with the subtype Spirit or the subtype Arcane.
fn spirit_or_arcane_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let words = q.words(asker.source);
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).has_subtype(words.subtype(Subtype::Spirit)) || q.chars(id).has_subtype(words.subtype(Subtype::Arcane)))
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(spirit_or_arcane_spell)], effects::counter_first_target), ..oracle::HISOKAS_DEFIANCE };
