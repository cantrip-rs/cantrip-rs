use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

const COPY: Question = Question::new(
    "ShaunCopy",
    "create a tapped and attacking token that's a copy of {subject}?",
    "It isn't legendary and is a Synth artifact creature too",
    "Create it",
    "Don't",
);

/// "Target attacking legendary creature you control other than Shaun" (CR 115.1).
fn other_attacking_legendary_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source)
        && (targets::LEGENDARY_CREATURE_YOU_CONTROL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.is_attacking(id))
}

/// "You may create a tapped and attacking token that's a copy of target attacking legendary creature you control other than
/// Shaun, except it's not legendary and it's a Synth artifact creature in addition to its other types." (CR 707.2, 707.9b, 508.4):
/// what it attacks is its controller's choice, and the exceptions are copiable values.
fn copy_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if !ask_may(g, item.controller, creature, Purpose::Ask(&COPY))? {
        return Ok(());
    }
    let synth = g.words(item.object).subtype(Subtype::Synth);
    let values = g.copiable_values(creature).nonlegendary().with_type(CardType::Artifact).with_type(CardType::Creature).with_subtype(synth);
    g.create_token_copies_attacking(values, item.controller, 1, true, None)?;
    Ok(())
}

/// "When Shaun leaves the battlefield, exile all Synth tokens you control." (CR 603.10a, 612.2): every Synth token you control as this
/// resolves, however it was made, all at once.
fn exile_synth_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let synth = g.words(item.object).subtype(Subtype::Synth);
    let tokens: Vec<ObjectId> = g.permanents_of(item.controller).into_iter()
        .filter(|&id| g.obj(id).token && g.chars(id).has_subtype(synth))
        .collect();
    g.exile_all(&tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ATTACK,
            copy_attacking,
            "Whenever you attack, you may create a tapped and attacking token that's a copy of target attacking legendary creature you control other than Shaun, except it's not legendary and it's a Synth artifact creature in addition to its other types.",
        )
        .targets(&[target(other_attacking_legendary_creature_you_control)]),
        triggered(triggers::THIS_LEAVES, exile_synth_tokens, "When Shaun leaves the battlefield, exile all Synth tokens you control."),
    ],
    ..oracle::SHAUN_FATHER_OF_SYNTHS
};
