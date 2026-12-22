use cantrip_api::*;
use cantrip_mechanics::{blitz, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature you control with mana value 4 or greater dies" (CR 700.4, 603.10a, 202.3): the
/// mana value is asked only of the other creature, as it last was on the battlefield; this creature counts whatever its own is.
fn this_or_another_with_mana_value_4_or_greater_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::this_or_another_creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if *old == me.source || q.mana_value(*old) >= 4 => Some(fired),
        _ => None,
    }
}

fn create_two_citizens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CITIZEN, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_with_mana_value_4_or_greater_dies),
            create_two_citizens,
            "Whenever this creature or another creature you control with mana value 4 or greater dies, create two 1/1 green and white Citizen creature tokens.",
        ),
    ],
    ways: &[blitz::way(mana("{2}{G}"), "Blitz {2}{G}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::CALDAIA_GUARDIAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN];
