use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When Derevi enters and whenever a creature you control deals combat damage to a player" (CR 603.2, 603.6a, 510.2): one ability with
/// two events, the second once for each creature.
fn enters_or_creature_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| triggers::creature_you_control_deals_combat_damage_to_player(q, me, event))
}

/// "You may tap or untap target permanent" (CR 701.26, 608.2d): tap, untap or neither, chosen as the trigger resolves.
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    choose::may_tap_or_untap_target(g, item, item.ability.card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[
        triggered(
            when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::DAMAGE.0), enters_or_creature_you_control_deals_combat_damage_to_player),
            tap_or_untap,
            "When Derevi enters and whenever a creature you control deals combat damage to a player, you may tap or untap target permanent.",
        )
        .targets(&[targets::PERMANENT]),
        // Put onto the battlefield only if it is still in the command zone when the ability resolves (CR 400.7).
        ability(cost("{1}{G}{W}{U}"), effects::return_this_card_to_battlefield, "{1}{G}{W}{U}: Put Derevi onto the battlefield from the command zone.")
            .from(ZoneKind::Command),
    ],
    ..oracle::DEREVI_EMPYRIAL_TACTICIAN
};
