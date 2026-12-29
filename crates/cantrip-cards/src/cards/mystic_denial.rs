use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature or sorcery spell" (CR 115.1, 205.2a): a spell on the stack that is a creature or a sorcery.
fn creature_or_sorcery_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Sorcery))
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(creature_or_sorcery_spell)], effects::counter_first_target), ..oracle::MYSTIC_DENIAL };
