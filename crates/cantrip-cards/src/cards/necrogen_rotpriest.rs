use cantrip_api::*;
use cantrip_mechanics::{effects, poison, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with toxic deals combat damage to a player" (CR 510.2, 603.2, 702.164a): toxic as the layers
/// give it to the creature as it dealt the damage. One trigger for each creature and player, "that player" the subject.
fn creature_you_control_with_toxic_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. } if q.chars(*source).toxic > 0 => {
            triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
        }
        _ => None,
    }
}

/// "Target creature you control with toxic" (CR 115.1, 702.164a).
fn creature_you_control_with_toxic(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.controller(id) == asker.controller
        && q.chars(id).is(CardType::Creature) && q.chars(id).toxic > 0)
}

/// "Target creature you control with toxic gains deathtouch until end of turn." (CR 611.2a, 702.2).
fn gain_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Deathtouch);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_with_toxic_deals_combat_damage_to_player),
            poison::give::<1>,
            "Whenever a creature you control with toxic deals combat damage to a player, that player gets an additional poison counter.",
        ),
        ability(cost("{1}{B}{G}"), gain_deathtouch, "{1}{B}{G}: Target creature you control with toxic gains deathtouch until end of turn.")
            .targets(&[target(creature_you_control_with_toxic)]),
    ],
    ..oracle::NECROGEN_ROTPRIEST
};
