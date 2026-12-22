use cantrip_api::*;
use cantrip_mechanics::exploit;
use cantrip_oracle as oracle;

/// "Return to their owners' hands all creatures your opponents control with toughness less than the exploited creature's
/// toughness": that creature, the trigger's subject, as it last was on the battlefield (CR 608.2h), the others as they are now.
fn return_the_less_tough(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(limit) = item.subject.object().and_then(|exploited| g.chars(exploited).toughness) else { return Ok(()) };
    let smaller: Vec<ObjectId> = g
        .state()
        .opponents(item.controller)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.toughness.is_some_and(|toughness| toughness < limit)
        })
        .collect();
    g.return_to_hand(&smaller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            return_the_less_tough,
            "When this creature exploits a creature, return to their owners' hands all creatures your opponents control with toughness less than the exploited creature's toughness.",
        ),
    ],
    ..oracle::PROFANER_OF_THE_DEAD
};
