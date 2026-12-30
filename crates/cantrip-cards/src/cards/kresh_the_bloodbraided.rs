use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature dies" (CR 700.4, 603.10a): any player's creature but Kresh, a token included. The creature that died, as it
/// last was on the battlefield, is the trigger's subject, so the ability can read its power (CR 608.2h).
fn another_creature_dies_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let died = triggers::dying(q, me.source, triggers::Which::Another, event, |q, id| q.chars(id).is(CardType::Creature))?;
    Fired::about(Target::Object(died))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_creature_dies_about_it),
        effects::may_put_counters_for_that_creatures_power_on_this,
        "Whenever another creature dies, you may put X +1/+1 counters on Kresh, where X is that creature's power.",
    )],
    ..oracle::KRESH_THE_BLOODBRAIDED
};
