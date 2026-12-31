use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, library, targets};
use cantrip_oracle as oracle;

/// "Feast of Flesh deals X damage to target creature and you gain X life, where X is 1 plus the number of cards named Feast of
/// Flesh in all graveyards." X is counted as the spell resolves (CR 608.2h), while it is still on the stack itself (CR 608.2n).
fn damage_and_gain_by_graveyard_count(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let named = graveyards::cards_in_graveyards(g.state()).filter(|&id| library::object_names(&*g, id).contains(&"Feast of Flesh")).count();
    let x = 1 + named as u32;
    effects::damage_target_and_gain_life(g, item, x, x as i32)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], damage_and_gain_by_graveyard_count), ..oracle::FEAST_OF_FLESH };
