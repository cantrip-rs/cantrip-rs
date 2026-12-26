use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, protection, targets, triggers};
use cantrip_oracle as oracle;

/// "If this creature is monstrous" (CR 603.4, 701.37b): an intervening if on the combat-damage trigger, true only while this
/// creature is monstrous.
fn this_is_monstrous(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).marks.monstrous
}

const MONSTROSITY: &str = "{4}{R}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "Whenever this creature deals combat damage to a player, if this creature is monstrous, destroy target enchantment that player controls.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{4}{R}{G}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, effects::destroy_first_target, TRIGGER)
            .targets(&[target(targets::enchantment_that_player_controls)])
            .condition(this_is_monstrous),
    ],
    // "Protection from enchantments" (CR 702.16): the creature cannot be targeted, enchanted or damaged by enchantment sources.
    statics: &[protection::from_type::<{ CardType::Enchantment as u8 }>("Protection from enchantments")],
    ..oracle::POLIS_CRUSHER
};
