use cantrip_api::*;
use cantrip_mechanics::{choose, copy, targets, triggers};
use cantrip_oracle as oracle;

/// The other permanents `you` control among the targets of `spell`, as it is on the stack or as it last was there (CR 608.2h).
fn your_other_targets(q: &dyn Query, spell: ObjectId, you: PlayerId, this: ObjectId) -> Vec<Target> {
    let Some(item) = targets::spell_or_last_known(q, spell) else { return Vec::new() };
    let mut found = Vec::new();
    for &target in q.state().targets(item) {
        let yours = target.object().is_some_and(|id| id != this && targets::permanent(q, id) && q.controller(id) == you);
        if yours && !found.contains(&target) {
            found.push(target);
        }
    }
    found
}

/// "Whenever you cast an instant or sorcery spell, if it targets one or more other permanents you control" (CR 603.4).
fn an_instant_or_sorcery_of_yours_targets_your_others(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_instant_or_sorcery(q, me, event)?;
    let spell = fired.subject.object()?;
    (!your_other_targets(q, spell, me.controller, me.source).is_empty()).then_some(fired)
}

/// "... create a token that's a copy of one of those permanents." (CR 603.4, 707.2): chosen as the ability resolves, among the
/// spell's targets that are still other permanents you control (the rulings), legal targets of the spell or not.
fn copy_one_of_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let those = your_other_targets(g, spell, item.controller, item.object);
    // A choice only where there are two or more to choose between.
    let chosen = match those.len() {
        0 | 1 => those.first().copied(),
        _ => choose::one_target(g, item.controller, item.object, those, "Choose a permanent to copy")?,
    };
    if let Some(Target::Object(permanent)) = chosen {
        g.create_token_copies(permanent, item.controller, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, an_instant_or_sorcery_of_yours_targets_your_others),
            copy_one_of_them,
            "Whenever you cast an instant or sorcery spell, if it targets one or more other permanents you control, create a token that's a copy of one of those permanents.",
        ),
        triggered(
            triggers::AN_OPPONENT_MAKES_YOU_DISCARD_THIS,
            copy::create_token_copy_of_target,
            "When a spell or ability an opponent controls causes you to discard this card, create a token that's a copy of target permanent.",
        )
        .targets(&[targets::PERMANENT])
        .functions_in(WHERE_A_DISCARD_ENDS),
    ],
    ..oracle::ORVAR_THE_ALL_FORM
};
