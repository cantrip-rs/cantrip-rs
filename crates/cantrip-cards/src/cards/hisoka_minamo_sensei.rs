use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "Counter target spell if it has the same mana value as the discarded card." (CR 202.3, 701.6a): both are read as this resolves, the
/// spell with the X chosen for it (CR 202.3e), and the card where its discard put it. A card whose characteristics are undefined there
/// has no mana value to match (CR 701.9c).
fn counter_if_same_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let value = g.mana_value(spell);
    let matches = hand::cards_discarded_to_pay(g, item, CostPart(0)).iter().any(|(card, _)| g.mana_value(*card) == value);
    if matches { effects::counter_first_target(g, item) } else { Ok(()) }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}").and(discard_cards(1)),
        counter_if_same_mana_value,
        "{2}{U}, Discard a card: Counter target spell if it has the same mana value as the discarded card.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::HISOKA_MINAMO_SENSEI
};
