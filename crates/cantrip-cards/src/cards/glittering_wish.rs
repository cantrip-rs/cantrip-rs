use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{outside, select};
use cantrip_oracle as oracle;

/// "A multicolored card": a card of two or more colors (CR 105.2b), judged as it is outside the game. A mono-coloured card and a
/// colourless one are refused.
fn multicolored(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).colors.0.count_ones() >= 2)
}

const MULTICOLORED: select::Part = select::part(&(multicolored as SelectFn), 0, "");
const MULTICOLORED_CARD: select::Selection = select::Selection::of(select::up_to(1), &[MULTICOLORED]).called("multicolored");

fn reveal_a_multicolored_card_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    outside::may_reveal_card_into_hand_and_exile_this(g, item, MULTICOLORED_CARD)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_a_multicolored_card_and_exile_this),
    ..oracle::GLITTERING_WISH
};
