use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Target Arcane spell" (CR 115.1, 205.3k): an Arcane spell on the stack.
fn arcane_spell(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == id) && q.chars(id).has_subtype(Subtype::Arcane))
}

const ARCANE_SPELL: TargetSpec = target(arcane_spell);

/// "You may change any targets of target Arcane spell." (CR 115.7c): its controller may keep each target, even an illegal one, or
/// change it to another legal one, only the completed set judged; a division stays as it was.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.choose_new_targets(item.target(0), item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[ARCANE_SPELL], effect), ..oracle::SIDESWIPE };
