use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::select::{up_to, Part, Selection};
use cantrip_mechanics::{hand, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "A creature, enchantment, or planeswalker card" (CR 205.2a): a card whose types, as it is in the hand, include one of them.
fn creature_enchantment_or_planeswalker(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.is(CardType::Creature) || chars.is(CardType::Enchantment) || chars.is(CardType::Planeswalker)
    })
}

const KIND: Part = part(&(creature_enchantment_or_planeswalker as SelectFn), 0, "");
const CARD_TO_DISCARD: Selection = Selection::of(up_to(1), &[KIND]).called("creature, enchantment, or planeswalker");

/// Mode 1: "Target opponent reveals their hand. You may choose a creature, enchantment, or planeswalker card from it. That player
/// discards that card." (CR 701.20a, 608.2d, 701.9a): choosing none is allowed (the ruling).
fn reveal_and_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    hand::reveal_and_may_choose_discard(g, item, opponent, CARD_TO_DISCARD)?;
    Ok(())
}

/// Mode 2: "Target opponent sacrifices an enchantment of their choice." (CR 701.21a)
fn sacrifice_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, opponent, item.object, 1, |chars| chars.is(CardType::Enchantment))?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(reveal_and_discard, "Target opponent reveals their hand. You may choose a creature, enchantment, or planeswalker card from it. That player discards that card.")
        .targets(&[targets::OPPONENT]),
    mode(sacrifice_an_enchantment, "Target opponent sacrifices an enchantment of their choice.").targets(&[targets::OPPONENT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::EXTRACT_THE_TRUTH };
