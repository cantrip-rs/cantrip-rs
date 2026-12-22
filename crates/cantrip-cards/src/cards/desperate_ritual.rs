use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add {R}{R}{R}" (CR 106.4): to the mana pool of the spell's controller, whichever spell has the text (CR 702.47c).
fn add_three_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], add_three_red), splice: Some(Splice::onto_arcane(cost("{1}{R}"))), ..oracle::DESPERATE_RITUAL };
