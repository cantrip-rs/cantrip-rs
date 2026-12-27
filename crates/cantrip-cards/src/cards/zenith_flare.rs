use cantrip_api::*;
use cantrip_mechanics::{cycling, effects, targets};
use cantrip_oracle as oracle;

/// "The number of cards with a cycling ability in your graveyard" (CR 608.2h), counted as the spell resolves.
fn cards_with_cycling_in_your_graveyard(g: &dyn Game, player: PlayerId) -> u32 {
    g.graveyard_of(player).into_iter().filter(|&card| cycling::has_cycling(g, card)).count() as u32
}

/// Deals X damage to the target and gains X life, X the count of cycling cards in the controller's graveyard.
fn flare(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cards_with_cycling_in_your_graveyard(g, item.controller);
    effects::damage_target_and_gain_life(g, item, x, x as i32)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], flare), ..oracle::ZENITH_FLARE };
