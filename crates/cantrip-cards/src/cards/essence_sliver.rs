use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever a Sliver deals damage" (CR 120.2, 603.2): each damage a Sliver deals, whoever controls it, combat or not, to a
/// player or a permanent. The subject is the player who controlled the Sliver as it dealt the damage. Damage of 0 is not
/// dealt (CR 120.8) and is no event. The type is read through the words of the source's text (CR 612.2).
fn a_sliver_deals_damage(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::Damage { source: from, controller, .. } if q.chars(from).has_subtype(q.words(source).subtype(Subtype::Sliver)) => {
            Fired::about(Target::Player(controller))
        }
        _ => None,
    }
}

/// "Its controller gains that much life" (CR 119.3): the Sliver's controller, the subject, not this ability's.
fn its_controller_gains_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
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
    .damage_amount()],
    ..oracle::ESSENCE_SLIVER
};
