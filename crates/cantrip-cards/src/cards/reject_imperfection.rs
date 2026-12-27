use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. If that spell's mana value was 3 or less, proliferate." (CR 701.6a, 701.34a): the mana value is read from
/// the spell on the stack before it is countered. With its only target gone the spell does nothing at all (CR 608.2b), so no
/// value is read and nothing proliferates.
fn counter_then_proliferate_if_cheap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cheap = targets::object(g, item, 0).is_some_and(|id| g.mana_value(id) <= 3);
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    if cheap {
        effects::proliferate(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_then_proliferate_if_cheap),
    ..oracle::REJECT_IMPERFECTION
};
