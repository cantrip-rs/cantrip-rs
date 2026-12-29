use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Swallowing Plague deals X damage to target creature and you gain X life." (CR 120.3, 119.3): the damage and the life gain are
/// both X, and the spell does nothing if its target has become illegal (CR 608.2b).
fn swallowing_plague_deals_x_and_you_gain_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target_x(g, item)?;
    effects::gain_x_life(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], swallowing_plague_deals_x_and_you_gain_x),
    ..oracle::SWALLOWING_PLAGUE
};
