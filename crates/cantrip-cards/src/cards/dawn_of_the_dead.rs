use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{delayed, haste_until_end_of_turn, targets, triggers};
use cantrip_oracle as oracle;

const RETURN: Question = Question::new(
    "ReturnToBattlefield",
    "return the targeted creature card to the battlefield?",
    "It gains haste until end of turn. Exile it at the beginning of the next end step.",
    "Return it",
    "Leave it",
);

/// "At the beginning of your upkeep, you lose 1 life."
fn lose_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    Ok(())
}

/// "you may return target creature card from your graveyard to the battlefield. That creature gains haste until end of turn.
/// Exile it at the beginning of the next end step." The target is chosen as the ability goes on the stack; the choice to
/// return it is made as it resolves (CR 603.5, 608.2d). If the target is no longer a legal target (CR 608.2b), nothing is
/// asked and nothing happens. A returned creature gets haste only while it is on the battlefield, and the delayed exile is
/// set up for the card it became (CR 603.7c, 400.7).
fn may_return_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if !ask_may(g, item.controller, item.object, Purpose::Ask(&RETURN))? {
        return Ok(());
    }
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if !g.is_on_battlefield(returned) {
        return Ok(());
    }
    haste_until_end_of_turn(g, item.object, returned);
    delayed::at_next_end_step(g, item, 0, Target::Object(returned));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, lose_1_life, "At the beginning of your upkeep, you lose 1 life."),
        triggered(triggers::YOUR_UPKEEP, may_return_with_haste,
            "At the beginning of your upkeep, you may return target creature card from your graveyard to the battlefield. That creature gains haste until end of turn. Exile it at the beginning of the next end step.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it.")],
    ..oracle::DAWN_OF_THE_DEAD
};
