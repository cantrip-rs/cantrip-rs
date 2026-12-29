use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {2} for each Wizard on the battlefield." (CR 118.12a): every permanent with that
/// subtype, whoever controls it, counted as this resolves; the payment is asked even when it is {0} (CR 118.5).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wizard = g.words(item.object).subtype(Subtype::Wizard);
    let wizards = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(wizard)).count() as u32;
    counter_unless_pays(g, item, 0, generic(2 * wizards))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::IXIDORS_WILL };
