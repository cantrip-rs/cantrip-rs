use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a tapped 2/2 black Zombie creature token." (CR 111.1, 110.5b): the token enters tapped under the trigger's controller.
fn create_a_tapped_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

/// "Whenever this creature or another Human creature you control dies" (CR 603.10a, 700.4): the Necromancer whatever it is by then,
/// another only if it was a Human creature as it last was on the battlefield.
fn this_or_another_human_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::ThisOrAnother, event, |q, id| {
        q.chars(id).is(CardType::Creature) && q.chars(id).has_subtype(q.words(me.source).subtype(Subtype::Human))
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_human_creature_you_control_dies),
        create_a_tapped_zombie,
        "Whenever this creature or another Human creature you control dies, create a tapped 2/2 black Zombie creature token.",
    )],
    ..oracle::XATHRID_NECROMANCER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
