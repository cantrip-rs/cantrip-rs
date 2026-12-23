use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::copy::copy_the_exiled_card;
use cantrip_mechanics::{hand, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "An instant card with mana value 2 or less" (CR 205.2a, 202.3): a card with the instant type as it is in the hand, its mana
/// value read there.
fn instant_with_mana_value_2_or_less(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Instant) && q.mana_value(card) <= 2)
}

const INSTANT_MV_2_OR_LESS: Part = part(&(instant_with_mana_value_2_or_less as SelectFn), 0, "");

/// "You may exile an instant card": up to one.
const EXILE_UP_TO_ONE: Selection = Selection::of(select::up_to(1), &[INSTANT_MV_2_OR_LESS]).called("instant with mana value 2 or less");

/// Imprint (CR 607.2a): "you may exile an instant card with mana value 2 or less from your hand", exiled with this artifact.
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::exile_from_your_hand_with(g, item, EXILE_UP_TO_ONE)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, imprint, "Imprint \u{2014} When this artifact enters, you may exile an instant card with mana value 2 or less from your hand."),
        ability(cost("{2}, {T}"), copy_the_exiled_card, "{2}, {T}: You may copy the exiled card. If you do, you may cast the copy without paying its mana cost."),
    ],
    ..oracle::ISOCHRON_SCEPTER
};
