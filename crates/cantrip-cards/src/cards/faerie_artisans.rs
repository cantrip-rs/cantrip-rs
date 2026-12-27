use cantrip_api::*;
use cantrip_mechanics::history::tokens_created_with;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "A nontoken creature an opponent controls enters" (CR 603.6a, 109.5), an ability about that creature.
fn an_opponents_nontoken_creature_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::a_nontoken_creature_enters(q, me.source, event)?;
    matches!(fired.subject, Target::Object(id) if q.controller(id) != me.controller).then_some(fired)
}

/// "Create a token that's a copy of that creature except it's an artifact in addition to its other types. Then exile all other tokens
/// created with this creature" (CR 707.9b, 607.2c): those this ability of this Faerie Artisans created before, still on the battlefield,
/// whoever controls them; each token a doubled creation makes now stays.
fn copy_it_and_exile_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let values = g.copiable_values(creature).with_type(CardType::Artifact);
    let made = g.create_token_copies_of(values, item.controller, 1)?;
    let creator = AbilityRef { card: g.card_id(&CARD), index: 0 };
    let mut others = tokens_created_with(&*g, g.linked(item), creator);
    others.retain(|id| !made.contains(id));
    g.exile_all(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, an_opponents_nontoken_creature_enters),
        copy_it_and_exile_the_others,
        "Whenever a nontoken creature an opponent controls enters, create a token that's a copy of that creature except it's an artifact in addition to its other types. Then exile all other tokens created with this creature.",
    )],
    ..oracle::FAERIE_ARTISANS
};
