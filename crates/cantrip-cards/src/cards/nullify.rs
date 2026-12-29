use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// A creature spell or an Aura spell on the stack (CR 115.1a, 205.3): the card type creature, or the subtype Aura, whatever else it is.
fn creature_or_aura_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Creature) || q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Aura)))
}

/// "Counter target creature or Aura spell." (CR 701.6, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_or_aura_spell)], effects::counter_first_target),
    ..oracle::NULLIFY
};
