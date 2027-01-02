use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, whenever a nontoken creature you control dies" (CR 603.7a): made as the enters ability resolves, it watches the
/// rest of the turn whether or not this creature is still on the battlefield, and sees it die too.
fn watch_deaths_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

/// `nontoken_creature_you_control_dies`, about the creature that died.
fn nontoken_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { old, .. } => triggers::nontoken_creature_you_control_dies(q, me, event).and(Fired::about(Target::Object(old))),
        _ => None,
    }
}

/// "Create a number of 1/1 green Saproling creature tokens equal to that creature's power." (CR 111.1, 608.2h, 107.1b): the power it last
/// had on the battlefield, none for one of zero or less.
fn saprolings_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let power = targets::power_or_last_known(g, creature).max(0) as u32;
    tokens::create(g, item.controller, &tokens::SAPROLING, power)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        watch_deaths_until_end_of_turn,
        "When this creature enters, until end of turn, whenever a nontoken creature you control dies, create a number of 1/1 green Saproling creature tokens equal to that creature's power.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, nontoken_creature_you_control_dies),
        saprolings_equal_to_its_power,
        "Whenever a nontoken creature you control dies, create a number of 1/1 green Saproling creature tokens equal to that creature's power.",
    )],
    ..oracle::INFESTED_THRINAX
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
