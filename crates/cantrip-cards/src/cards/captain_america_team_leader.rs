use cantrip_api::*;
use cantrip_mechanics::effects::gain_until_end_of_turn;
use cantrip_mechanics::{lands, targets, triggers};
use cantrip_oracle as oracle;

/// "It gains vigilance and haste until end of turn. Put a +1/+1 counter on that Hero and a +1/+1 counter on Captain America."
/// (CR 611.2a, 122.1): both counters together, each on whichever of the two is still there.
fn rally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(hero) = item.subject.object() else { return Ok(()) };
    instruction(g, |g| {
        gain_until_end_of_turn(g, item.object, hero, Keyword::Vigilance);
        gain_until_end_of_turn(g, item.object, hero, Keyword::Haste);
    });
    g.end_sentence();
    let counters: Vec<(ObjectId, CounterKind, i32)> =
        [hero, item.object].into_iter().filter(|&id| targets::permanent(g, id)).map(|id| (id, CounterKind::PlusOne, 1)).collect();
    g.add_counters_together(&counters);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Hero) }>),
        rally,
        "Whenever another Hero you control enters, it gains vigilance and haste until end of turn. Put a +1/+1 counter on that Hero and a +1/+1 counter on Captain America.",
    )],
    ..oracle::CAPTAIN_AMERICA_TEAM_LEADER
};
