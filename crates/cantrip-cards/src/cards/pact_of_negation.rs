use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. At the beginning of your next upkeep, pay {3}{U}{U}. If you don't, you lose the game." The
/// spell counters its target (CR 701.6), then sets up the payment (`delayed::at_your_next_upkeep`). It is set up whether or
/// not the target could be countered (the ruling: a spell that can't be countered still leaves the payment owed); a spell
/// whose target has become illegal does not resolve at all (CR 608.2b), and sets up nothing.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::counter_target(g, item, 0);
    delayed::at_your_next_upkeep(g, item);
    Ok(())
}

/// "Pay {3}{U}{U}. If you don't, you lose the game."
fn pay_or_lose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::pay_or_lose_the_game(g, item, cost("{3}{U}{U}"))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effect),
    delayed: &[delayed_trigger(pay_or_lose, "At the beginning of your next upkeep, pay {3}{U}{U}. If you don't, you lose the game.")],
    ..oracle::PACT_OF_NEGATION
};
