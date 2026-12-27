use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent to its owner's hand. If that permanent had mana value 3 or less, proliferate." (CR 608.2h,
/// 701.34a): the mana value is the permanent's as it last was on the battlefield, so it is read before the return. With its only
/// target gone the spell does nothing at all (CR 608.2b), so no value is read and nothing proliferates.
fn return_then_proliferate_if_cheap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cheap = targets::object(g, item, 0).is_some_and(|id| g.mana_value(id) <= 3);
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    if cheap {
        effects::proliferate(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], return_then_proliferate_if_cheap),
    ..oracle::SERUM_SNARE
};
