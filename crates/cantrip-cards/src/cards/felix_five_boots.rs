use cantrip_api::*;
use cantrip_mechanics::triggers::{creature_you_control_deals_combat_damage_to_player, ward};
use cantrip_oracle as oracle;

/// "If a creature you control dealing combat damage to a player causes a triggered ability of a permanent you control to trigger,
/// that ability triggers an additional time." (CR 603.2d): Felix's own controller for both, and any player for the damage.
fn combat_damage_to_player_triggers_again(q: &dyn Query, me: &Asker, event: &Event, triggering: &Triggering) -> bool {
    triggering.of_a_permanent_controlled_by(me.controller) && creature_you_control_deals_combat_damage_to_player(q, me, event).is_some()
}

pub static CARD: CardDef = CardDef {
    abilities: &[ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    additional_triggers: &[combat_damage_to_player_triggers_again],
    ..oracle::FELIX_FIVE_BOOTS
};
