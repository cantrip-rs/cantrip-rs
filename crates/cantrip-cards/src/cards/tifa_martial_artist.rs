use cantrip_api::*;
use cantrip_mechanics::{effects, history::first_combat_phase_of_the_turn, melee, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more creatures you control with power 7 or greater deal combat damage to a player" (CR 510.2, 603.2c): the
/// power each has as it deals the damage. With `sums_per_subject`, one trigger for each player the batch damaged.
fn creature_you_control_with_power_seven_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, .. } if q.chars(*from).power.unwrap_or(0) >= 7 => {
            triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
        }
        _ => None,
    }
}

/// "Untap all creatures you control. If it's the first combat phase of your turn, there is an additional combat phase after this
/// phase" (CR 701.26b, 500.8): the "if" is asked as the second sentence is done, so later triggers still untap.
fn untap_yours_and_add_a_combat_phase_in_your_first(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_all_creatures_you_control(g, item)?;
    g.end_sentence();
    if g.state().turn.active == item.controller && first_combat_phase_of_the_turn(g, &g.item_asker(item, item.controller)) {
        g.add_combat_phase();
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        melee::TRIGGER,
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_with_power_seven_deals_combat_damage_to_player),
            untap_yours_and_add_a_combat_phase_in_your_first,
            "Whenever one or more creatures you control with power 7 or greater deal combat damage to a player, untap all creatures you control. If it's the first combat phase of your turn, there is an additional combat phase after this phase.",
        )
        .sums_per_subject(),
    ],
    ..oracle::TIFA_MARTIAL_ARTIST
};
