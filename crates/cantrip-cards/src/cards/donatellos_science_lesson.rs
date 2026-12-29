use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures. Up to two target players each draw a card." (CR 115.1, 601.2c): two groups of targets, each
/// with its own up to two (CR 115.1a). Creatures are tapped first (CR 608.2c), then each player still legal draws one (CR 121.1);
/// the creature slot and the player slot are read separately, so an illegal target in one group does not stop the other.
fn tap_creatures_then_players_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    g.end_sentence();
    effects::target_players_each_draw::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[up_to(2, targets::CREATURE.filter), up_to(2, targets::PLAYER.filter)], tap_creatures_then_players_draw),
    ..oracle::DONATELLOS_SCIENCE_LESSON
};
