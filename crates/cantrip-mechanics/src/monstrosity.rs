//! Monstrosity N (CR 701.37a): "If this permanent isn't monstrous, put N +1/+1 counters on it and it becomes monstrous." The core
//! does it (`Game::monstrosity`); these are it as an ability's whole effect.

use cantrip_api::*;

/// "Monstrosity `N`" (CR 701.37a): the permanent the ability is on gets the counters and becomes monstrous; one that is monstrous
/// already, or has left the battlefield, is not changed. Alpha Deathclaw (4), Ember Swallower (3) and Colossus of Akros (10)
/// print it.
pub fn monstrosity_of_this<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.monstrosity(item.object, N);
    Ok(())
}

/// "Monstrosity X" (CR 701.37a) where X is announced as the ability is activated (CR 107.3a) or is the result of a roll in its
/// cost (`StackItem::x`). With X 0 the permanent gets no counters and becomes monstrous. Domesticated Hydra, Hydra Broodmaster,
/// Polukranos, World Eater, Vitality Hunter, Death Kiss and Clay Golem print it.
pub fn monstrosity_x_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.monstrosity(item.object, item.x as i32);
    Ok(())
}
