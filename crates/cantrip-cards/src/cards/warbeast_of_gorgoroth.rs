use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::{dying, Which};
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature you control with power 4 or greater dies" (CR 700.4, 603.10a, 700.7): this creature
/// whatever its power, as it last was (`Which::ThisOrAnother` admits the source without asking); another creature only when it
/// was a creature with power 4 or more as it last was on the battlefield, and you controlled it then.
fn this_or_creature_you_control_with_power_four_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::ThisOrAnother, event, |q, id| {
        q.chars(id).is(CardType::Creature) && q.chars(id).power.is_some_and(|power| power >= 4)
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_creature_you_control_with_power_four_dies),
        amass_orcs::<2>,
        "Whenever this creature or another creature you control with power 4 or greater dies, amass Orcs 2.",
    )],
    ..oracle::WARBEAST_OF_GORGOROTH
};
