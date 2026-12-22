use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// The shield against the source chosen as the Pact resolves (CR 609.7a, 615.8; it is not targeted), then the delayed triggered
/// ability (CR 603.7) for the first upkeep of its controller's turn that has not begun yet. The payment is owed whether or not
/// the shield ever prevents anything.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_time_chosen_source_would_damage_you(g, item, 0)?;
    g.end_sentence();
    g.delayed_trigger(
        DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(item.controller) },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::None,
    );
    Ok(())
}

/// "Pay {1}{W}{W}. If you don't, you lose the game." (CR 118.12, 104.3e): the ability's controller may pay as it resolves,
/// making mana while asked (CR 605.3a); one who declines, or cannot pay, loses. Passing never answers it.
fn pay_or_lose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Pay", "pay {cost}?", "If you don't, you lose the game", "Pay {cost}", "Don't pay").no_default();
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{W}{W}"), &QUESTION)? {
        g.lose_game(item.controller);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    granted_preventions: &[
        GrantedPreventionDef {
        // "You gain life equal to the damage prevented this way": part of the damage event (CR 120.4's Awe Strike example).
        gain_prevented: true,
        text: "The next time a source of your choice would deal damage to you this turn, prevent that damage. You gain life equal to the damage prevented this way.",
        ..prevention::FROM_CHOSEN_SOURCE
    },
    ],
    delayed: &[
        delayed_trigger(pay_or_lose, "At the beginning of your next upkeep, pay {1}{W}{W}. If you don't, you lose the game."),
    ],
    ..oracle::INTERVENTION_PACT
};
