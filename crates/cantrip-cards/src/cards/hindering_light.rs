use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target spell that targets you or a permanent you control" (CR 115.1): a spell on the stack, one of whose targets is
/// the player this ability's controller is, or a permanent on the battlefield that player controls. Asked as the spell
/// is cast and again as it resolves (CR 608.2b), so a spell whose targets changed, or a permanent that changed hands
/// or left (a new object, CR 400.7), stops being a legal target.
fn targets_you_or_yours(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(spell) = t else { return false };
    let Some(item) = q.state().stack.iter().find(|i| i.kind == StackKind::Spell && i.object == spell) else { return false };
    q.state().targets(item).contains(&Target::Player(asker.controller))
        || targets::spell_targets_permanent_controlled_by(q, item, asker.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets_you_or_yours)], effects::counter_first_target_then_draw),
    ..oracle::HINDERING_LIGHT
};
