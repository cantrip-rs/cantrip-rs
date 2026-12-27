use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers};
use cantrip_oracle as oracle;

fn another_legendary_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::Another, event, |q, id| {
        q.chars(id).is(CardType::Creature) && q.chars(id).supertypes.legendary
    })?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}

fn copy_as_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let words = g.words(item.object);
    let (black, zombie) = (words.color(Color::Black), words.subtype(Subtype::Zombie));
    let values = g.copiable_values(creature).nonlegendary().sized(2, 2).with_color(black).with_subtype(zombie);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// Vigilance and ward {2} (CR 702.20, 702.21), and vigilance for the other Zombies. The token copies the legendary creature as it last was on the
/// battlefield (CR 707.2, 608.2h), a token too, except that it isn't legendary, is 2/2 and is black and a Zombie besides its other colors
/// and types (CR 707.9b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("ward {2}"),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_legendary_creature_you_control_dies),
            copy_as_a_zombie,
            "Whenever another legendary creature you control dies, create a token that's a copy of that creature, except it's not legendary and it's a 2/2 black Zombie in addition to its other colors and types.",
        ),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>,
        statics::have_vigilance,
        "Other Zombies you control have vigilance.",
    )],
    ..oracle::RATADRABIK_OF_URBORG
};
