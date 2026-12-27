use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Volt Charge deals 3 damage to any target. Proliferate." (CR 120.3, 701.34a, 608.2c): the damage goes to the spell's target,
/// which may be a player or a creature, then proliferate chooses any number of permanents and players with a counter.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<3>(g, item)?;
    g.end_sentence();
    effects::proliferate(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effect), ..oracle::VOLT_CHARGE };
