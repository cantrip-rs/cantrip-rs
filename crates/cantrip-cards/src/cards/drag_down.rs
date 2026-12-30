use cantrip_api::*;
use cantrip_mechanics::{domain, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -1/-1 until end of turn for each basic land type among lands you control": the types are counted once, as this resolves, for its controller (CR 305.6, 608.2h).
fn gets_minus_one_minus_one_for_each_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as i32;
    if let Some(creature) = targets::object(g, item, 0) {
        pump(g, item.object, creature, -n, -n);
    }
    Ok(())
}

/// "Domain \u{2014} Target creature gets -1/-1 until end of turn for each basic land type among lands you control." (CR 611.2a, 305.6).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], gets_minus_one_minus_one_for_each_type), ..oracle::DRAG_DOWN };
