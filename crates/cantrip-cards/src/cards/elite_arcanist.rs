use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::copy::{exiled_card_mana_value, may_cast_a_copy_without_paying};
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::hand;
use cantrip_mechanics::triggers::{a_card_is_exiled_with_this, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "An instant card" (CR 205.2a): a card with the instant type as it is in the hand; a card with flash is no instant card for that.
fn instant_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Instant))
}

const INSTANT: Part = part(&(instant_card as SelectFn), 0, "");

/// "You may exile an instant card": up to one.
const EXILE_UP_TO_ONE: Selection = Selection::of(select::up_to(1), &[INSTANT]).called("instant card");

/// Imprint (CR 607.2a): "you may exile an instant card from your hand", exiled with this creature.
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::exile_from_your_hand_with(g, item, EXILE_UP_TO_ONE)?;
    Ok(())
}

/// "Copy the exiled card. You may cast the copy without paying its mana cost" (CR 707.12, 608.2g): the copy is mandatory, the cast is
/// the controller's choice (`may_cast_a_copy_without_paying`). Each card exiled with this creature (CR 607.2a) is copied; with none,
/// there is nothing to copy.
fn copy_the_exiled_card_and_may_cast_it_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for card in g.exiled_with(g.linked(item)) {
        may_cast_a_copy_without_paying(g, item.controller, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, imprint, "When this creature enters, you may exile an instant card from your hand."),
        // "X is the mana value of the exiled card" (CR 107.3c): defined by the text, so not announced. Only with a card exiled.
        ability(cost("{X}").and(TAP), copy_the_exiled_card_and_may_cast_it_free, "{X}, {T}: Copy the exiled card. You may cast the copy without paying its mana cost. X is the mana value of the exiled card.")
            .x_is(exiled_card_mana_value)
            .condition(a_card_is_exiled_with_this),
    ],
    ..oracle::ELITE_ARCANIST
};
