use cantrip_api::*;
use cantrip_mechanics::{backup, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed abilities below it, deathtouch
/// (CR 702.2b) and the combat-damage return, until end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[Keyword::Deathtouch], Some(0))
}

/// "Whenever this creature deals combat damage to a player or battle, return target creature card from your graveyard to the
/// battlefield" (CR 510.2, 603.2c): the target is chosen as the trigger goes on the stack, from your graveyard (CR 115.1).
const RETURN: AbilityDef = triggered(
    triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT,
    effects::return_first_target_to_battlefield,
    "Whenever this creature deals combat damage to a player or battle, return target creature card from your graveyard to the battlefield.",
)
.targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]);

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following abilities until end of turn.", backup), RETURN],
    delayed: &[RETURN],
    ..oracle::ARCHPRIEST_OF_SHADOWS
};
