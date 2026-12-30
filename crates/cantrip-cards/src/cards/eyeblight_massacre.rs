use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Non-Elf creatures get -2/-2 until end of turn."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_where(g, item.object, |q, id| !q.chars(id).has_subtype(q.words(item.object).subtype(Subtype::Elf)), -2, -2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EYEBLIGHT_MASSACRE };
