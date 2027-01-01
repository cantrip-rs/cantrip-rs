use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Surveil 1." (CR 701.6a, 701.25): a spell that can't be countered is a legal target, and the surveil
/// still happens (the card's ruling).
fn counter_then_surveil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    effects::surveil(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_then_surveil), ..oracle::SINISTER_SABOTAGE };
