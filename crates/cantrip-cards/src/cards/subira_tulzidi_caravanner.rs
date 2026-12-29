use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target creature with power 2 or less" (CR 115.1, 109.5): any controller's creature other than the source.
fn other_creature_with_power_2_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::other_creature_filter(q, asker, t) && targets::creature_with_power_at_most::<2>(q, asker, t)
}

/// "Whenever a creature you control with power 2 or less deals combat damage to a player" (CR 510.2, 603.2, 608.2h): the
/// creature's power is read as the damage is dealt, and "you" is the delayed ability's controller.
fn small_creature_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: from, .. } = event else { return None };
    if q.chars(*from).power.unwrap_or(0) > 2 {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
}

/// "Until end of turn, whenever a creature you control with power 2 or less deals combat damage to a player, draw a card." (CR
/// 603.7b): a delayed triggered ability made as this resolves, for the rest of the turn, whether or not Subira stays.
fn watch_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}"), effects::target_creature_cant_be_blocked_this_turn, "{1}: Another target creature with power 2 or less can't be blocked this turn.")
            .targets(&[target(other_creature_with_power_2_or_less)]),
        ability(
            cost("{1}{R}, {T}").and(DISCARD_HAND),
            watch_this_turn,
            "{1}{R}, {T}, Discard your hand: Until end of turn, whenever a creature you control with power 2 or less deals combat damage to a player, draw a card.",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, small_creature_you_control_deals_combat_damage_to_player),
        |g, item| effects::draw(g, item, 1),
        "Whenever a creature you control with power 2 or less deals combat damage to a player, draw a card.",
    )],
    ..oracle::SUBIRA_TULZIDI_CARAVANNER
};
