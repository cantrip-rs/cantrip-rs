use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::select::{part, up_to};
use cantrip_oracle as oracle;

/// "An enchantment or land card" (CR 205.2a): a card with either card type, as it is in the library.
fn enchantment_or_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Enchantment) || q.chars(card).is(CardType::Land))
}

/// "Look at the top four cards of your library. You may reveal an enchantment or land card from among them and put it into your
/// hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 701.20e, 609.3).
fn commune(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = Selection::new(up_to(1)).with(part(&(enchantment_or_land as SelectFn), 0, "")).called("enchantment or land");
    look_at_top_select(g, item.controller, item.object, 4, rule, true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], commune), ..oracle::COMMUNE_WITH_SPIRITS };
