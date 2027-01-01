use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ReturnWithFinality",
    "return the target creature card to the battlefield?",
    "If you do, it returns with a finality counter on it",
    "Return it",
    "Don't",
);

/// "Target creature card with power less than Mirko's from your graveyard" (CR 115.1, 208.1, 113.7a): the power of Mirko as it is
/// now or as it last was on the battlefield (`power_or_last_known`), read again as the ability resolves (CR 608.2b).
const CREATURE_CARD_WITH_LESS_POWER_THAN_THIS_IN_YOUR_GRAVEYARD: TargetSpec = target(|q, asker, t| {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).power.unwrap_or(0) < targets::power_or_last_known(q, asker.source))
});

/// "You may return target creature card ... to the battlefield with a finality counter on it" (CR 603.5, 110.2a): the may is
/// asked on resolution, and a target gone as the ability resolves returns nothing (CR 608.2b).
fn may_return_with_finality(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may_enter(g, item.controller, item.object, &[(card, item.controller)], Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.put_onto_battlefield_with_counters(card, item.controller, false, &[(CounterKind::Finality, 1)])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_SURVEIL, effects::plus_one_counter_on_this, "Whenever you surveil, put a +1/+1 counter on Mirko."),
        triggered(triggers::YOUR_END_STEP, may_return_with_finality, "At the beginning of your end step, you may return target creature card with power less than Mirko's from your graveyard to the battlefield with a finality counter on it.")
            .targets(&[CREATURE_CARD_WITH_LESS_POWER_THAN_THIS_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::MIRKO_OBSESSIVE_THEORIST
};
