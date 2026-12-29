use cantrip_api::*;
use cantrip_mechanics::tokens::{self, THOPTER};
use cantrip_mechanics::{counter_target, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Create X 1/1 colorless Thopter artifact creature tokens with flying, where X is that spell's mana
/// value." (CR 701.6a, 202.3, 608.2b-c): the mana value is read of the spell on the stack, X included (CR 202.3e), before it
/// is countered. A spell that can't be countered is still counted; with the target gone the spell does nothing.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(spell);
    counter_target(g, item, 0);
    g.end_sentence();
    tokens::create(g, item.controller, &THOPTER, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], resolve), ..oracle::ACCESS_DENIED };

pub static EXTRA: &[&CardDef] = &[&THOPTER];
