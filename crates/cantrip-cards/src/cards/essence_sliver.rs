use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever a Sliver deals damage" (CR 120.2, 603.2c): all the damage a Sliver deals at one time, whoever controls it, combat or
/// not, to players and permanents (`.sums_per_subject()`). A Sliver is a permanent, or was one as it last existed (CR 109.2,
/// 608.2h: one sacrificed for the damage it deals), never a spell or a card elsewhere; it is the subject. Damage of 0 is not dealt
/// (CR 120.8) and is no event. The type is read through the words of the source's text (CR 612.2).
fn a_sliver_deals_damage(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::Damage { source: from, .. }
            if q.obj(from).zone.is(ZoneKind::Battlefield) && q.chars(from).has_subtype(q.words(source).subtype(Subtype::Sliver)) =>
        {
            Fired::about(Target::Object(from))
        }
        _ => None,
    }
}

/// "Its controller gains that much life" (CR 119.3): the Sliver's controller as the ability resolves, or as it
/// last existed (CR 608.2h), not this ability's.
fn its_controller_gains_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(sliver) = item.subject.object() {
        let player = g.controller(sliver);
        g.gain_life(player, item.matched_damage_amount() as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, a_sliver_deals_damage),
        its_controller_gains_that_much_life,
        "Whenever a Sliver deals damage, its controller gains that much life.",
    )
    .damage_amount()
    .sums_per_subject()],
    ..oracle::ESSENCE_SLIVER
};
