use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/3 red Spawn creature token (CR 111.4). The Lost and the Damned makes it.
pub static SPAWN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Spawn)
};

/// "A land you control enters from anywhere other than your hand" (CR 603.2, 400.3): a land this permanent's controller controls
/// enters the battlefield from any zone but its owner's hand. A land from another player's hand is from outside the owner's hand,
/// so it counts.
fn land_you_control_enters_from_outside_your_hand(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && q.chars(*new).is(CardType::Land)
                && !(from.is(ZoneKind::Hand) && q.obj(*new).owner == me.controller) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever a land you control enters from anywhere other than your hand or you cast a spell from anywhere other than your hand"
/// (CR 603.2): one trigger with two events, so the matcher listens to both zone changes and spell casts and takes whichever
/// one happened. A spell cast from your hand fires nothing; a land fired by the first half is never also a spell.
fn a_land_or_a_spell_from_outside_your_hand(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    land_you_control_enters_from_outside_your_hand(q, me, event).or_else(|| triggers::you_cast_a_spell_from_outside_your_hand(q, me, event))
}

/// "Create a 3/3 red Spawn creature token." (CR 111.1)
fn create_a_spawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SPAWN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::SPELL_CAST.0), a_land_or_a_spell_from_outside_your_hand),
        create_a_spawn,
        "Whenever a land you control enters from anywhere other than your hand or you cast a spell from anywhere other than your hand, create a 3/3 red Spawn creature token.",
    )],
    ..oracle::THE_LOST_AND_THE_DAMNED
};

pub static EXTRA: &[&CardDef] = &[&SPAWN];
