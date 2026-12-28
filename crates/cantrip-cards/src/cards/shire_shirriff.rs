use cantrip_api::*;
use cantrip_mechanics::{effects, exile_target_until_leaves_effect, select, targets, triggers};
use cantrip_oracle as oracle;

fn a_token(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| q.obj(id).token)
}

const TOKEN: Part = select::part(&(a_token as SelectFn), 0, "");

/// "When this creature enters, you may sacrifice a token. When you do, exile target creature an opponent controls until this
/// creature leaves the battlefield." (CR 701.21a, 603.12): the token is chosen as the ability resolves, and declining is the
/// empty answer to an up-to-one choice. The reflexive ability triggers only for a token actually sacrificed, and takes its
/// target as it goes on the stack. If this creature has left by the time it resolves, nothing is exiled (CR 610.3b).
fn sacrifice_a_token_to_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let rule = Selection::of(select::up_to(1), &[TOKEN]).called("token");
    if effects::may_sacrifice(g, you, item.object, rule)?.is_empty() {
        return Ok(());
    }
    let this = g.card_id(&CARD);
    g.reflexive_trigger(item.object, you, AbilityRef::delayed(this, 0), Target::None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        sacrifice_a_token_to_exile,
        "When this creature enters, you may sacrifice a token. When you do, exile target creature an opponent controls until this creature leaves the battlefield.",
    )],
    delayed: &[delayed_trigger(exile_target_until_leaves_effect, "When you do, exile target creature an opponent controls until this creature leaves the battlefield.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::SHIRE_SHIRRIFF
};
