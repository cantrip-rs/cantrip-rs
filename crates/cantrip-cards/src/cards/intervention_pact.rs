use cantrip_api::*;
use cantrip_mechanics::{delayed, prevention};
use cantrip_oracle as oracle;

/// The shield against the source chosen as the Pact resolves (CR 609.7a, 615.8; it is not targeted), then the payment
/// (`delayed::at_your_next_upkeep`). The payment is owed whether or not the shield ever prevents anything.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_time_chosen_source_would_damage_you(g, item, 0)?;
    g.end_sentence();
    delayed::at_your_next_upkeep(g, item);
    Ok(())
}

/// "Pay {1}{W}{W}. If you don't, you lose the game."
fn pay_or_lose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::pay_or_lose_the_game(g, item, cost("{1}{W}{W}"))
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
