use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put a bounty counter on target creature." (CR 122.1).
fn put_a_bounty_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Bounty, 1);
    Ok(())
}

/// "Whenever a creature with a bounty counter on it dies" (CR 700.4, 603.10a): any creature, whoever controls it and
/// whoever put the counter there (the ruling), judged as it last was on the battlefield; the creature is the subject.
fn a_creature_with_a_bounty_dies(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield)
                && to.is(ZoneKind::Graveyard)
                && q.chars(*old).is(CardType::Creature)
                && q.obj(*old).counters(CounterKind::Bounty) > 0 =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Each of its controller's opponents draws a card and gains 2 life." (CR 102.2, 121.2c, 608.2c): the opponents of the
/// creature's last controller, in turn order from the active player; all of them draw, then all of them gain the life. The
/// ability's controller may or may not be among them.
fn its_controllers_opponents_draw_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let controller = g.controller(creature);
    let opponents: Vec<PlayerId> = {
        let state = g.state();
        state.apnap().filter(|&p| state.opponents(controller).any(|o| o == p)).collect()
    };
    for &player in &opponents {
        g.draw(player, 1);
    }
    for &player in &opponents {
        g.gain_life(player, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{1}, {T}"), put_a_bounty_counter, "{1}, {T}: Put a bounty counter on target creature. Activate only as a sorcery.")
            .targets(&[targets::CREATURE])
            .sorcery_speed(),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_creature_with_a_bounty_dies),
            its_controllers_opponents_draw_and_gain,
            "Whenever a creature with a bounty counter on it dies, each of its controller's opponents draws a card and gains 2 life.",
        ),
    ],
    ..oracle::BOUNTY_BOARD
};
