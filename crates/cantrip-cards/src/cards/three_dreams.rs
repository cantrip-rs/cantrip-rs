use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to three Aura cards with different names, reveal them, put them into your hand, then
/// shuffle." (CR 701.23, 701.23b, 201.2b, 701.24a): as few as none may be found.
fn dreams(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::new(select::up_to(3))
        .with(select::subtype_card(Subtype::Aura))
        .with(select::DIFFERENT_NAMES)
        .called("Aura");
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], dreams), ..oracle::THREE_DREAMS };
