use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new(
    "SacrificeAngelicRenewal",
    "sacrifice this enchantment?",
    "If you do, return {subject} to the battlefield",
    "Sacrifice this enchantment",
    "Don't sacrifice",
);

/// "Whenever a creature is put into your graveyard from the battlefield, you may sacrifice this enchantment. If you do, return
/// that card to the battlefield." (CR 603.10a, 118.12, 400.7e): asked as the ability resolves, and only while this enchantment
/// can be sacrificed. The sacrifice is done whether or not there is then a card to return (a token has none); a merged
/// permanent's cards all return (CR 731.3c).
fn may_sacrifice_to_return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let you = item.controller;
    if !g.can_sacrifice(you, item.object) || !effects::ask_may(g, you, item.object, Purpose::Ask(&SACRIFICE))? {
        return Ok(());
    }
    g.sacrifice(you, &[item.object]);
    g.end_sentence();
    let cards: Vec<(ObjectId, PlayerId)> = g
        .found_all_after_move(creature)
        .into_iter()
        .filter(|&card| g.obj(card).zone == Zone::graveyard(you))
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_PUT_INTO_YOUR_GRAVEYARD_FROM_THE_BATTLEFIELD,
        may_sacrifice_to_return_it,
        "Whenever a creature is put into your graveyard from the battlefield, you may sacrifice this enchantment. If you do, return that card to the battlefield.",
    )],
    ..oracle::ANGELIC_RENEWAL
};
