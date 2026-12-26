use cantrip_api::*;
use cantrip_mechanics::select::{self, as_many_as_can, Selection};
use cantrip_mechanics::{effects, triggers::EACH_PLAYERS_UPKEEP};
use cantrip_oracle as oracle;

/// "A creature they control", chosen on resolution (CR 608.2d): not optional, and with no creature nothing is returned.
const CREATURE: Selection = Selection::of(as_many_as_can(1), &[select::CREATURE]).called("creature");

/// "That player returns a creature they control to its owner's hand": the player whose upkeep it is chooses, not the enchantment's
/// controller.
fn that_player_returns_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_returns_a_permanent_to_hand(g, item, CREATURE)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_PLAYERS_UPKEEP,
        that_player_returns_a_creature,
        "At the beginning of each player's upkeep, that player returns a creature they control to its owner's hand.",
    )],
    ..oracle::SUNKEN_HOPE
};
