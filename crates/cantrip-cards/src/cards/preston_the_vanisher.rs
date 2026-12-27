use cantrip_api::*;
use cantrip_mechanics::{copy, effects, history, lands, targets, triggers};
use cantrip_oracle as oracle;

fn another_nontoken_creature_you_control_enters_uncast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, .. } if history::cast_of(q, *new).is_some() => None,
        _ => triggers::another_nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>(q, me, event),
    }
}

fn copy_as_an_illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let values = copy::copy_except_its_a(g, item.object, creature, Subtype::Illusion, ColorSet::of(Color::White), 0, 1);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// "If it wasn't cast" is asked of the creature as it enters, and the answer never changes (CR 603.4). The token is an Illusion instead of the
/// creature's other creature types and white instead of its other colors, and 0/1 (CR 707.9b, 707.9d). Any five Illusions pay for the
/// second ability, Preston among them if he is one.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_nontoken_creature_you_control_enters_uncast),
            copy_as_an_illusion,
            "Whenever another nontoken creature you control enters, if it wasn't cast, create a token that's a copy of that creature, except it's a 0/1 white Illusion.",
        ),
        ability(
            cost("{1}{W}").and(sacrifice(5, targets::filters::land_type::<{ lands::sub(Subtype::Illusion) }>)),
            effects::exile_first_target,
            "{1}{W}, Sacrifice five Illusions: Exile target nonland permanent.",
        )
        .targets(&[targets::NONLAND_PERMANENT]),
    ],
    ..oracle::PRESTON_THE_VANISHER
};
