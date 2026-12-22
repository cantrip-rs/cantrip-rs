use cantrip_api::*;
use cantrip_mechanics::library::find_to_hand;
use cantrip_mechanics::select::{self, Selection, up_to};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "A snow permanent card, a legendary card, or a Saga card" (CR 701.23, 205.4a, 205.3h): a snow permanent card, or any
/// legendary card, or any Saga card (an enchantment type).
fn snow_permanent_legendary_or_saga(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        (chars.supertypes.snow && targets::is_permanent_card(&chars)) || chars.supertypes.legendary || chars.has_subtype(Subtype::Saga)
    })
}

/// The one card the search finds: "a snow permanent card, a legendary card, or a Saga card", which may be left unfound (CR 701.23b).
const SNOW_PERMANENT_LEGENDARY_OR_SAGA_CARD: Selection =
    Selection::of(up_to(1), &[select::part(&(snow_permanent_legendary_or_saga as SelectFn), 0, "")]).called("snow permanent, legendary or Saga");

/// "Search your library for a snow permanent card, a legendary card, or a Saga card, reveal it, put it into your hand, then shuffle.
/// You gain 1 life for each {S} spent to cast this spell." (CR 701.23, 107.4h): the life is the snow mana spent to cast the spell
/// (a copy was not cast and has none), read from the spell's record of the payment, as the spell resolves. Paying no snow mana gains none.
fn search_and_gain_life_for_each_snow_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let snow = g.history().mana_from_spent_to_cast(item.object, SourceKind::Snow) as i32;
    find_to_hand(g, item.controller, item.object, SNOW_PERMANENT_LEGENDARY_OR_SAGA_CARD, true)?;
    effects::gain_life(g, item, snow)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_and_gain_life_for_each_snow_mana), ..oracle::SEARCH_FOR_GLORY };
