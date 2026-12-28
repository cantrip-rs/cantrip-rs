use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Target Arcane spell" (CR 115.1, 205.3k): an Arcane spell on the stack.
fn arcane_spell(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == id) && q.chars(id).has_subtype(Subtype::Arcane))
}

const ARCANE_SPELL: TargetSpec = target(arcane_spell);

pub static CARD: CardDef = CardDef { spell: spell(&[ARCANE_SPELL], effects::choose_new_targets_for_first_target), ..oracle::SIDESWIPE };
