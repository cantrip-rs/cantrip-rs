use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, return target creature card from your graveyard to the battlefield. You lose life equal to that
/// card's mana value." The target is checked as the ability resolves (CR 608.2b); the mana value is read from the card in
/// the graveyard (CR 202.3), where an {X} in its cost is 0 (CR 202.3e).
fn return_target_and_lose_life_equal_to_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(card) as i32;
    g.put_onto_battlefield(card, item.controller, false)?;
    g.lose_life(item.controller, mana_value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_target_and_lose_life_equal_to_its_mana_value,
        "When this creature enters, return target creature card from your graveyard to the battlefield. You lose life equal to that card's mana value.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::PHYREXIAN_DELVER
};
