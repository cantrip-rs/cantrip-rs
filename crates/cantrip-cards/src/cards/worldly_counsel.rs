use cantrip_api::*;
use cantrip_mechanics::{domain, library::{look_at_top, Rest}};
use cantrip_oracle as oracle;

/// "Domain — Look at the top X cards of your library, where X is the number of basic land types among lands you control. Put one of
/// those cards into your hand and the rest on the bottom of your library in any order." The count is taken as the spell resolves
/// (CR 608.2h); a library shorter than X shows what it has (CR 609.3).
fn look_at_top_domain_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = domain::count(g, item.controller) as usize;
    look_at_top(g, item.controller, item.object, x, (1, 1), false, |_| true, Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], look_at_top_domain_cards), ..oracle::WORLDLY_COUNSEL };
