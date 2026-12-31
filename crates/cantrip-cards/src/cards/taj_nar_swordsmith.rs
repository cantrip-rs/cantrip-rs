use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new(
    "SearchLibrary",
    "pay {X}?",
    "Search for an Equipment card with mana value X or less",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "When this creature enters, you may pay {X}. If you do, search your library for an Equipment card with mana value X or less,
/// put that card onto the battlefield, then shuffle." (CR 107.3f, 118.12, 701.23): X is chosen and paid as the trigger resolves, 0
/// included. Declining pays nothing and searches nothing, so the library is not shuffled; a paid X whose search finds nothing still
/// shuffles (CR 701.23b).
fn pay_x_then_search_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(x) = g.may_pay_x(g.item_asker(item, you), item.object, cost("{X}"), PayX::ANY, &PAY_X)? else { return Ok(()) };
    library::find_to_battlefield(g, you, item.object, select::EQUIPMENT_CARD.with(select::mana_value_at_most(x)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        pay_x_then_search_equipment,
        "When this creature enters, you may pay {X}. If you do, search your library for an Equipment card with mana value X or less, put that card onto the battlefield, then shuffle.",
    )],
    ..oracle::TAJ_NAR_SWORDSMITH
};
