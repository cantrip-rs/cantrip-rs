use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Sacrifice any number of lands, then add that much {C}." (CR 701.21a, 106.4): one colorless mana for each land actually
/// sacrificed. The lands are part of the effect, not a cost, so they can still be tapped for mana first.
fn sacrifice_lands_then_add_that_much_colorless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = effects::sacrifice_any_number_of_lands(g, item.controller, item.object)?;
    g.add_mana(item.controller, Mana::C, sacrificed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], sacrifice_lands_then_add_that_much_colorless), ..oracle::MANA_SEISM };
