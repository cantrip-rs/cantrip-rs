use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{outside, select};
use cantrip_oracle as oracle;

/// "An instant card": a card that is an instant (CR 205.2a), judged as it is outside the game.
fn instant(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Instant))
}

const INSTANT: select::Part = select::part(&(instant as SelectFn), 0, "");
const INSTANT_CARD: select::Selection = select::Selection::of(select::up_to(1), &[INSTANT]).called("instant");

fn reveal_an_instant_card_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    outside::may_reveal_card_into_hand_and_exile_this(g, item, INSTANT_CARD)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_an_instant_card_and_exile_this),
    ..oracle::CUNNING_WISH
};
