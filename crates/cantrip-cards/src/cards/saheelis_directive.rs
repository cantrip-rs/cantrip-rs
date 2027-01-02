use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::select::{self, ARTIFACT};
use cantrip_oracle as oracle;

/// "Reveal the top X cards of your library. You may put any number of artifact cards with mana value X or less from among them
/// onto the battlefield. Then put all cards revealed this way that weren't put onto the battlefield into your graveyard." The same
/// steps as Genesis Wave with an artifact card in place of a permanent card: each card is judged alone for "mana value X or less"
/// (CR 202.3e; the ruling: it is not a total), and X is the number chosen as it was cast (CR 107.3), so X = 0 reveals nothing
/// (CR 701.20). Improvise (CR 702.126) is paid by the oracle's `pay_with`, not here.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::new(select::ANY_NUMBER).with(ARTIFACT).with(select::mana_value_at_most(item.x)).called("artifact");
    library::reveal_top_select_onto_battlefield_rest_to_graveyard(g, item.controller, item.object, item.x as usize, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::SAHEELIS_DIRECTIVE
};
