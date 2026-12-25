use cantrip_api::*;
use cantrip_mechanics::{effects::this_gets, fight, library};
use cantrip_oracle as oracle;

/// "Whenever another creature becomes the target of an ability of a land you control named Labyrinth of Skophos" (CR 115.1, 201.2a):
/// whoever controls the creature; the land is judged by the name it has.
fn another_creature_targeted_by_your_labyrinth(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::BecameTarget { target: Target::Object(creature), by, ability: true, .. } = event else { return None };
    let another = *creature != me.source && q.chars(*creature).is(CardType::Creature);
    let yours = q.controller(*by) == me.controller && q.chars(*by).is(CardType::Land);
    (another && yours && library::object_names(q, *by).contains(&"Labyrinth of Skophos"))
        .then(|| Fired::about(Target::Object(*creature)))
        .flatten()
}

/// "You may have this creature fight that creature" (CR 608.2d, 701.14b): the ability resolves before the Labyrinth's, and nothing
/// fights if either creature is gone.
fn may_fight_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    fight::may_have_this_fight(g, item, creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}"), this_gets::<1, -1>, "{1}: This creature gets +1/-1 until end of turn."),
        triggered(
            when_asked(EventMask::BECAME_TARGET, another_creature_targeted_by_your_labyrinth),
            may_fight_that_creature,
            "Whenever another creature becomes the target of an ability of a land you control named Labyrinth of Skophos, you may have this creature fight that creature. (Each deals damage equal to its power to the other.)",
        ),
    ],
    ..oracle::SKOPHOS_MAZE_WARDEN
};
