use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target spell cast from a graveyard" (CR 115.1, 601.2a): the spell's zone of casting, as its cast was recorded, is a graveyard.
fn spell_cast_from_a_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if history::cast_from_graveyard(q.history(), id).is_some())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(spell_cast_from_a_graveyard)], effects::counter_first_target_then_draw), ..oracle::LAQUATUSS_DISDAIN };
