use cantrip_api::*;
use cantrip_mechanics::{delayed, tokens};
use cantrip_oracle as oracle;

/// A 4/4 red Giant creature token (CR 111.4, 205.3m).
pub static GIANT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    ..token!(Giant)
};

/// "Create a 4/4 red Giant creature token." (CR 111.2, 701.7a), then the payment owed (`delayed::at_your_next_upkeep`), whatever
/// becomes of the token (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GIANT, 1)?;
    g.end_sentence();
    delayed::at_your_next_upkeep(g, item);
    Ok(())
}

/// "Pay {4}{R}. If you don't, you lose the game."
fn pay_or_lose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::pay_or_lose_the_game(g, item, cost("{4}{R}"))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    delayed: &[delayed_trigger(pay_or_lose, "At the beginning of your next upkeep, pay {4}{R}. If you don't, you lose the game.")],
    ..oracle::PACT_OF_THE_TITAN
};

pub static EXTRA: &[&CardDef] = &[&GIANT];
