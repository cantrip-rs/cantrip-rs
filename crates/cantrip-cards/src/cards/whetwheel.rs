use cantrip_api::*;
use cantrip_mechanics::{library, morph, targets};
use cantrip_oracle as oracle;

/// "Target player mills X cards" (CR 701.17a): X is the value announced as the ability is activated (CR 602.2b, 601.2b), `item.x`.
fn mill_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::each_target_player_mills(g, item, item.x as u32)
}

/// Morph {3} (CR 702.37). The ability's cost is {X}{X} and {T} (CR 602.2b); the target is any player.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}")), "Morph {3}")],
    abilities: &[ability(cost("{X}{X}").and(TAP), mill_x, "{X}{X}, {T}: Target player mills X cards.").targets(&[targets::PLAYER])],
    ..oracle::WHETWHEEL
};
