use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Choose target creature you control. Each creature you control other than the chosen creature becomes a copy of that creature
/// until end of turn, except it isn't legendary" (CR 115.1, 707.2, 707.9b, 611.2a): the chosen creature's copiable values are read
/// as they are when this resolves (CR 608.2h), without legendary, and each other creature you control (Loki too) becomes a copy of
/// them until the end of the turn. Copies keep their own counters and not the chosen creature's (CR 707.2). With the chosen
/// creature gone nothing happens (CR 608.2b).
fn each_other_creature_becomes_a_copy_of_the_chosen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(chosen) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(chosen).nonlegendary();
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != chosen && g.chars(id).is(CardType::Creature)).collect();
    copy::become_copies(g, item.object, &others, values, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP),
        each_other_creature_becomes_a_copy_of_the_chosen,
        "{U}, {T}: Choose target creature you control. Each creature you control other than the chosen creature becomes a copy of that creature until end of turn, except it isn't legendary. Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])
    .sorcery_speed()],
    ..oracle::LOKI_LORD_OF_MISRULE
};
