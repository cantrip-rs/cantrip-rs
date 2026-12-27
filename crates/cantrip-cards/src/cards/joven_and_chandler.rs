use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever an artifact is put into a graveyard from the battlefield" (CR 603.10a), about that artifact, for its mana value.
fn artifact_put_into_a_graveyard(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::artifact_put_into_a_graveyard_from_the_battlefield(q, source, event)?;
    match event {
        Event::ZoneChange { old, .. } => Fired::about(Target::Object(*old)),
        _ => None,
    }
}

/// "Put a number of +1/+1 counters equal to that artifact's mana value on Joven and Chandler." (CR 122.1, 202.3, 608.2h): its mana
/// value as it last was on the battlefield.
fn counters_for_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(artifact) = item.subject else { return Ok(()) };
    let amount = g.mana_value(artifact);
    g.add_counters(item.object, CounterKind::PlusOne, amount as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, artifact_put_into_a_graveyard),
            counters_for_its_mana_value,
            "Whenever an artifact is put into a graveyard from the battlefield, put a number of +1/+1 counters equal to that artifact's mana value on Joven and Chandler.",
        ),
        ability(
            cost("{R}{R}{R}, {T}"),
            effects::gain_control_untap_haste_until_end_of_turn,
            "{R}{R}{R}, {T}: Gain control of target artifact until end of turn. Untap it. It gains haste until end of turn.",
        )
        .targets(&[targets::ARTIFACT]),
    ],
    ..oracle::JOVEN_AND_CHANDLER
};
