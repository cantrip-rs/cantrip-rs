use cantrip_api::intrinsic::ward_counter;
use cantrip_api::*;
use cantrip_mechanics::embalm;
use cantrip_oracle as oracle;

/// "Whenever this creature becomes the target of a spell or ability for the first time each turn" (CR 115.1, 603.2): the creature
/// became the target of a spell or an ability, whoever controls it, and no earlier event this turn made it the target of one. The
/// history is as it was just before this event (the same test `valiant` makes for its controller). The subject is the spell, or
/// the ability as a stack object (CR 113.3), that the trigger counters.
fn first_targeting_each_turn(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::BecameTarget { target: Target::Object(t), by, ability, serial, .. } = event else { return None };
    if *t != source {
        return None;
    }
    let before = q.history().this_turn().iter().any(|r| {
        matches!(r.event, Event::BecameTarget { target: Target::Object(o), .. } if o == source)
    });
    if before {
        return None;
    }
    Fired::about(if *ability { Target::Ability(*serial) } else { Target::Object(*by) })
}

/// "counter that spell or ability" (CR 701.6a): the spell or ability the trigger names is countered, as ward counters the one
/// it names (`ward_counter`); one that has left the stack is not countered.
fn counter_that_spell_or_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_counter(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_TARGET, first_targeting_each_turn).for_the_first_time(),
            counter_that_spell_or_ability,
            "Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability.",
        ),
        embalm::ability(
            mana("{5}{U}{U}"),
            "Embalm {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Sphinx with no mana cost. Embalm only as a sorcery.)",
        ),
    ],
    ..oracle::GLYPH_KEEPER
};
