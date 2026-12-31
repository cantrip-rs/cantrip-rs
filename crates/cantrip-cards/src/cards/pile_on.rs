use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature or planeswalker. Surveil 2." (CR 701.8a, 701.25a, 608.2c): the surveil follows whether or not the
/// target was destroyed (indestructible); with the only target illegal the spell does neither (CR 608.2b). Convoke is the card's JSON.
fn destroy_then_surveil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    effects::surveil(g, item, 2)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_OR_PLANESWALKER], destroy_then_surveil), ..oracle::PILE_ON };
