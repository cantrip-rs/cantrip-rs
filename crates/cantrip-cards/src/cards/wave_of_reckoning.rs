use cantrip_api::*;
use cantrip_mechanics::{effects, fight};
use cantrip_oracle as oracle;

/// "Each creature deals damage to itself equal to its power." (CR 120.3, 101.4).
fn reckoning(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    fight::each_damages_itself(g, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], reckoning), ..oracle::WAVE_OF_RECKONING };
