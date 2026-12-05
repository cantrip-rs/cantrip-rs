//! "The greatest toughness among creatures you control" (CR 208.1): Abzan Monument, Ghalta, the Immovable and Glint Weaver ask
//! it.

use cantrip_api::*;

/// The greatest toughness among the creatures `player` controls, as the characteristics are now (CR 208.1), signed. A
/// creature has a toughness, so a creature whose toughness is not a number is not one to count; with no creature the value
/// is 0. A negative greatest toughness is returned as it is: an effect that sets a token's power and toughness to it (Abzan
/// Monument's X/X Spirit) makes a token of that size (CR 107.1b's exception, CR 111.3; owner's ruling, #3716). A caller that
/// uses it as an amount - life, a cost reduction - counts a negative one as 0 itself, at the use (CR 107.1b).
pub fn among_creatures_you_control(q: &dyn Query, player: PlayerId) -> i32 {
    q.permanents_of(player)
        .into_iter()
        .map(|id| q.chars(id))
        .filter(|c| c.is(CardType::Creature))
        .filter_map(|c| c.toughness)
        .max()
        .unwrap_or(0)
}
