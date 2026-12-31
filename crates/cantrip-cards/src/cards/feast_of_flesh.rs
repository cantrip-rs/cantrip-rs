use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// The cards named Feast of Flesh in every graveyard (CR 109.1, 400.1): the spell itself is still on the stack, so it is not counted.
fn feast_of_flesh_cards_in_all_graveyards(q: &dyn Query, player: PlayerId) -> u32 {
    std::iter::once(player)
        .chain(q.state().opponents(player))
        .flat_map(|p| q.state().graveyard_cards(p).collect::<Vec<_>>())
        .filter(|&id| library::object_names(q, id).contains(&"Feast of Flesh"))
        .count() as u32
}

/// "Feast of Flesh deals X damage to target creature and you gain X life, where X is 1 plus the number of cards named Feast of
/// Flesh in all graveyards." X is counted as the spell resolves (CR 608.2h).
fn damage_and_gain_by_graveyard_count(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = 1 + feast_of_flesh_cards_in_all_graveyards(&*g, item.controller);
    effects::damage_target_and_gain_life(g, item, x, x as i32)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], damage_and_gain_by_graveyard_count), ..oracle::FEAST_OF_FLESH };
