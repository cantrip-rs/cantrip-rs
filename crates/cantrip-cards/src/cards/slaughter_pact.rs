use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature." (CR 701.8a), then the payment owed (`delayed::at_your_next_upkeep`), whether or not the
/// creature was destroyed (the ruling). A spell whose target is illegal does not resolve and sets up nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    delayed::at_your_next_upkeep(g, item);
    Ok(())
}

/// "Pay {2}{B}. If you don't, you lose the game."
fn pay_or_lose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::pay_or_lose_the_game(g, item, cost("{2}{B}"))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], effect),
    delayed: &[delayed_trigger(pay_or_lose, "At the beginning of your next upkeep, pay {2}{B}. If you don't, you lose the game.")],
    ..oracle::SLAUGHTER_PACT
};
