use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, regenerate, targets};
use cantrip_oracle as oracle;

/// "Target spell that targets you" (CR 115.1): a spell on the stack that is a legal spell target and has this spell's
/// controller among its targets. Asked of the stack item, so the spell it was cast with is what counts.
fn spell_that_targets_you_filter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.state().stack.iter().find(|i| i.object == id).is_some_and(|i| q.state().targets(i).contains(&Target::Player(asker.controller))))
}

const SPELL_THAT_TARGETS_YOU: TargetSpec = target(spell_that_targets_you_filter);

/// "Choose one" (CR 700.2): the prevention, the regeneration and the counter, each its own mode.
static MODAL: ModalDef = modes(&[
    mode(prevention::all_combat_damage_listed_first_this_turn, "Prevent all combat damage that would be dealt this turn."),
    mode(regenerate::target_effect, "Regenerate target creature.").targets(&[targets::CREATURE]),
    mode(effects::counter_first_target, "Counter target spell that targets you.").targets(&[SPELL_THAT_TARGETS_YOU]),
]);

/// The prevention's text is granted to the spell itself, as for Lull (CR 615.1).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::DAWN_CHARM
};
