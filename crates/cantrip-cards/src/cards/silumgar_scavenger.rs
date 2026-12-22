use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature you control dies" (CR 603.10a), about the creature that died, for "that creature".
fn another_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::another_creature_you_control_dies(q, me, event)?;
    let Event::ZoneChange { old, .. } = event else { return None };
    Fired::about(Target::Object(*old))
}

/// "Put a +1/+1 counter on this creature. It gains haste until end of turn if it exploited that creature."
fn counter_and_haste_if_exploited(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    if item.subject.object().is_some_and(|died| exploit::exploited(g, item.object, died)) {
        effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Haste);
    }
    Ok(())
}

/// Flying is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_dies),
            counter_and_haste_if_exploited,
            "Whenever another creature you control dies, put a +1/+1 counter on this creature. It gains haste until end of turn if it exploited that creature.",
        ),
    ],
    ..oracle::SILUMGAR_SCAVENGER
};
