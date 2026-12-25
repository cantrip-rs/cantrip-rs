use cantrip_api::*;
use cantrip_mechanics::select::{self, as_many_as_can, Selection};
use cantrip_mechanics::{effects, triggers::A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER};
use cantrip_oracle as oracle;

/// "A land they control", chosen on resolution (CR 608.2d), tapped or untapped: with no land nothing is returned.
const LAND: Selection = Selection::of(as_many_as_can(1), &[select::LAND]).called("land");

/// "That player returns a land they control to its owner's hand": the player who cast the spell chooses. The ability resolves before
/// that spell does, and whether or not it is still on the stack.
fn that_player_returns_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_returns_a_permanent_to_hand(g, item, LAND)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER,
        that_player_returns_a_land,
        "Whenever a player casts a spell, that player returns a land they control to its owner's hand.",
    )],
    ..oracle::MANA_BREACH
};
