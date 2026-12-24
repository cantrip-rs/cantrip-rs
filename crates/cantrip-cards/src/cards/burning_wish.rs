use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{outside, select};
use cantrip_oracle as oracle;

/// "A sorcery card": a card that is a sorcery (CR 205.2a), judged as it is outside the game.
fn sorcery(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Sorcery))
}

const SORCERY: select::Part = select::part(&(sorcery as SelectFn), 0, "");
const SORCERY_CARD: select::Selection = select::Selection::of(select::up_to(1), &[SORCERY]).called("sorcery");

fn reveal_a_sorcery_card_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    outside::may_reveal_card_into_hand_and_exile_this(g, item, SORCERY_CARD)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_a_sorcery_card_and_exile_this),
    ..oracle::BURNING_WISH
};
