use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1} for each blue permanent you control." (CR 118.12a): counted as this resolves; the
/// payment is asked even when it is {0} (CR 118.5).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blue = g.words(item.object).color(Color::Blue);
    let blue_permanents = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).colors.has(blue)).count() as u32;
    counter_unless_pays(g, item, 0, generic(blue_permanents))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::SPELL_SYPHON };
