use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a commander you control deals combat damage to an opponent" (CR 510.2, 603.2, 903.3): any player's commander that this
/// permanent's controller controls (the ruling), more than no damage (CR 120.8). The opponent hit is the subject and the commander
/// rides in `data[1]`, so "it" is that commander however things have changed by then.
fn commander_you_control_hits_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, target: Target::Player(player), amount, kind, .. } = event else { return None };
    if kind.is_combat() && *amount > 0 && q.controller(*source) == me.controller && q.obj(*source).commander && q.state().opponents(me.controller).any(|p| p == *player) {
        return Some(Fired { subject: Target::Player(*player), data: [0, source.0] });
    }
    None
}

/// "It deals that much damage to each other opponent" (CR 120.3, 608.2h): the commander is the source, not Kediss, and the damage
/// is not combat damage.
fn it_deals_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::deals_that_much_damage_to_each_other_opponent(g, item, ObjectId(item.data[1]))
}

/// Partner is deck construction only (CR 702.124a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, commander_you_control_hits_an_opponent),
        it_deals_that_much,
        "Whenever a commander you control deals combat damage to an opponent, it deals that much damage to each other opponent.",
    )
    .damage_amount()],
    ..oracle::KEDISS_EMBERCLAW_FAMILIAR
};
