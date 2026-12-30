use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

/// "Target Elf card from your graveyard" (CR 115.1, 205.3g): a card in your graveyard with the Elf subtype, read through the words
/// of this card's text (CR 612.2).
fn elf_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Elf])
}

/// "Return target Elf card from your graveyard to your hand. You gain life equal to that card's power." The power is the card's
/// as it sits in the graveyard, read before it moves (the ruling, CR 608.2c); a card with no power gains 0 life, which is nothing to do.
fn return_and_gain_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let power = g.chars(card).power.unwrap_or(0).max(0);
    g.return_to_hand(&[card]);
    g.end_sentence();
    g.gain_life(item.controller, power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS_OR_ATTACKS, return_and_gain_its_power, "Whenever this creature enters or attacks, return target Elf card from your graveyard to your hand. You gain life equal to that card's power.")
        .targets(&[target(elf_card_in_your_graveyard)])],
    ..oracle::MIRKWOOD_ELK
};
