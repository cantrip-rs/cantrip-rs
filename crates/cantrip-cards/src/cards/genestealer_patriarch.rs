use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature with an infection counter on it dies" (CR 700.4, 603.10a), about that creature, which the token copies.
fn infected_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_with_counter_dies::<{ CounterKind::Infection as usize }>(q, me, event)?;
    match *event {
        Event::ZoneChange { old, .. } => Some(Fired { subject: Target::Object(old), ..fired }),
        _ => None,
    }
}

/// "You create a token that's a copy of that creature, except it's a Tyranid in addition to its other types." (CR 707.2, 707.9b, 608.2h):
/// the creature as it last existed on the battlefield.
fn create_a_tyranid_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    copy::create_token_copy_with_subtype(g, item.object, item.controller, creature, Subtype::Tyranid, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS_SUBJECT,
            |g, item| {
                if let Some(creature) = targets::object(g, item, 0) {
                    g.add_counters(creature, CounterKind::Infection, 1);
                }
                Ok(())
            },
            "Genestealer's Kiss \u{2014} Whenever this creature attacks, put an infection counter on target creature defending player controls.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, infected_creature_dies),
            create_a_tyranid_copy,
            "Children of the Cult \u{2014} Whenever a creature with an infection counter on it dies, you create a token that's a copy of that creature, except it's a Tyranid in addition to its other types.",
        ),
    ],
    ..oracle::GENESTEALER_PATRIARCH
};
