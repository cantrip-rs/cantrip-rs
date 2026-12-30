use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::select::{self, Selection};
use cantrip_oracle as oracle;

/// One of each of a creature card and a land card; a card that is both can be either.
fn a_creature_and_a_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_of_each(choice, |card| q.chars(card).is(CardType::Creature), |card| q.chars(card).is(CardType::Land))
}

/// Both, or the one there is when the graveyard holds no such pair (CR 609.3).
const A_CREATURE_CARD_AND_A_LAND_CARD: Selection =
    Selection::of(select::exactly(2), &[select::part(&(a_creature_and_a_land as SelectFn), 0, "a creature card and a land card")])
        .called("creature and land");

/// "Mill four cards, then return a creature card and a land card from your graveyard to your hand." (CR 701.17a, 608.2c): both are
/// chosen from the graveyard as the mill left it, neither a target, and are returned together.
fn mill_four_then_return_a_creature_card_and_a_land_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card(g, item, 4, A_CREATURE_CARD_AND_A_LAND_CARD)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], mill_four_then_return_a_creature_card_and_a_land_card), ..oracle::SUDDEN_RECLAMATION };
