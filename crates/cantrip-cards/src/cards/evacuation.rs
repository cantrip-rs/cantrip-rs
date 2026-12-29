use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Return all creatures to their owners' hands." (CR 400.7, 101.4): every creature at once, tokens too.
fn evacuate(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    g.return_to_hand(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], evacuate), ..oracle::EVACUATION };
