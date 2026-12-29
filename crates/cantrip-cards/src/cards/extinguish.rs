use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sorcery spell" (CR 115.1a, 307.1): a spell on the stack with the card type sorcery.
fn sorcery_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Sorcery))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(sorcery_spell)], effects::counter_first_target),
    ..oracle::EXTINGUISH
};
