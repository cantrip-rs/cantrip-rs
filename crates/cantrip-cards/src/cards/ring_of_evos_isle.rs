use cantrip_api::*;
use cantrip_mechanics::attach::{enchanted_creature_gains_until_end_of_turn, equip, plus_one_counter_on_equipped_creature_if_it_is};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Equipped creature gains hexproof until end of turn." (CR 611.2a, 702.11b): the creature the Ring is attached to as the
/// ability resolves, or was as it left the battlefield (CR 608.2h); not a target. The effect stays on that creature whatever
/// becomes of the Ring (CR 611.2c).
fn equipped_creature_gains_hexproof(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    enchanted_creature_gains_until_end_of_turn(g, item, Keyword::Hexproof);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}"), equipped_creature_gains_hexproof, "{2}: Equipped creature gains hexproof until end of turn."),
        triggered(
            triggers::YOUR_UPKEEP,
            plus_one_counter_on_equipped_creature_if_it_is::<{ Color::Blue as u8 }>,
            "At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's blue.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::RING_OF_EVOS_ISLE
};
