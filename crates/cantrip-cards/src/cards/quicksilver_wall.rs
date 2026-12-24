use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{4}: Return this creature to its owner's hand. Any player may activate this ability." (CR 602.1, 602.2): the ability is
/// put on the stack by whichever player activates it, and it still returns this creature to its owner's hand.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}"), effects::return_this_to_hand, "{4}: Return this creature to its owner's hand. Any player may activate this ability.").any_player_may_activate()],
    ..oracle::QUICKSILVER_WALL
};
