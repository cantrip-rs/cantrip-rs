use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonartifact spell" (CR 115.1a, 112.1): an artifact creature spell is none.
fn nonartifact_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).is(CardType::Artifact))
}

/// "Counter target nonartifact spell unless its controller pays {2}." (CR 118.12a, 701.6a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonartifact_spell)], effects::counter_first_target_unless_pays::<2>),
    ..oracle::REVOLUTIONARY_REBUFF
};
