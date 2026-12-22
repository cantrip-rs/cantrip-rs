use cantrip_api::intrinsic;
use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever a Sliver creature you control becomes the target of a spell or ability an opponent controls" (CR 115.1, 603.2c): each
/// such creature is its own event; a spell or ability of one of your opponents only, and only a creature on the battlefield.
/// The subject is the spell, or the source of the ability (`ward_targeted_by`), as ward's is.
fn sliver_creature_you_control_targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), by, controller, ability, serial }
            if q.state().opponents(me.controller).any(|p| p == *controller)
                && q.is_on_battlefield(*t)
                && q.controller(*t) == me.controller
                && q.chars(*t).is(CardType::Creature)
                && q.chars(*t).has_subtype(q.words(me.source).subtype(Subtype::Sliver)) =>
        {
            Some(Fired {
                subject: if *ability { Target::Ability(*serial) } else { Target::Object(*by) },
                data: [controller.0 as u32, by.0],
            })
        }
        _ => None,
    }
}

/// "counter that spell or ability unless its controller pays {2}" (CR 118.12a, 701.6a): the pay question and the counter are
/// ward's (`ward_counter`), so a spell or an ability is countered the same way ward counters it.
fn counter_unless_its_controller_pays_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payer = PlayerId(item.data[0] as u8);
    if !g.may_pay_worded(g.item_asker(item, payer), intrinsic::ward_targeted_by(item), cost("{2}"), intrinsic::countered_unless_paid(item.subject))? {
        intrinsic::ward_counter(g, item);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, sliver_creature_you_control_targeted_by_an_opponent),
        counter_unless_its_controller_pays_two,
        "Whenever a Sliver creature you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {2}.",
    )],
    ..oracle::DIFFUSION_SLIVER
};
