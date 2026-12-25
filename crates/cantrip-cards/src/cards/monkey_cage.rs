use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "create a 2/2 green Monkey creature token" (CR 111.1): the one private token this artifact makes.
static MONKEY: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Monkey)
};

/// "When a creature enters" (CR 603.6a): any player's, a token too, and this artifact itself if it entered as a creature.
fn a_creature_enters(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Creature) => Fired::about(Target::Object(*new)),
        _ => None,
    }
}

/// "Sacrifice this artifact and create X 2/2 green Monkey creature tokens, where X is that creature's mana value": the value it has
/// as the ability resolves, or had as it left the battlefield (CR 608.2h). The Monkeys come even if the Cage is gone.
fn sacrifice_this_and_make_monkeys(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let x = g.mana_value(creature);
    effects::sacrifice_self(g, item)?;
    tokens::create(g, item.controller, &MONKEY, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, a_creature_enters),
        sacrifice_this_and_make_monkeys,
        "When a creature enters, sacrifice this artifact and create X 2/2 green Monkey creature tokens, where X is that creature's mana value.",
    )],
    ..oracle::MONKEY_CAGE
};

pub static EXTRA: &[&CardDef] = &[&MONKEY];
