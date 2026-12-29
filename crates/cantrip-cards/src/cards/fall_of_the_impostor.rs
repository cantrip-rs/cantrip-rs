use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets};
use cantrip_oracle as oracle;

/// III: "Exile a creature with the greatest power among creatures target opponent controls." (CR 701.13a, 208.1, 608.2b): the
/// power is read as the chapter resolves, from the creatures that player controls at that time (2021-02-05 ruling); with the
/// opponent's target illegal, nothing happens (CR 608.2b), and with no creature there is none to exile. Where several are tied
/// for the greatest power, the ability's controller chooses which one is exiled (2021-02-05 ruling). The chapter targets only the
/// player, so a creature with protection from white can be exiled (2021-02-05 ruling).
fn iii_exile_a_creature_with_the_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<(ObjectId, i32)> = g
        .permanents_of(opponent)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .map(|id| (id, targets::power_or_last_known(g, id)))
        .collect();
    let Some(greatest) = creatures.iter().map(|&(_, power)| power).max() else { return Ok(()) };
    let eligible: Vec<ObjectId> = creatures.iter().filter(|&&(_, power)| power == greatest).map(|&(id, _)| id).collect();
    let picked = choose::select(g, item.controller, item.object, Purpose::Exile, eligible, select::Selection::new(select::exactly(1)))?;
    g.exile_all(&picked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::plus_one_counter_on_target, "I — Put a +1/+1 counter on up to one target creature.")
            .targets(&[targets::CREATURE.optional()]),
        chapter(2, effects::plus_one_counter_on_target, "II — Put a +1/+1 counter on up to one target creature.")
            .targets(&[targets::CREATURE.optional()]),
        chapter(3, iii_exile_a_creature_with_the_greatest_power, "III — Exile a creature with the greatest power among creatures target opponent controls.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::FALL_OF_THE_IMPOSTOR
};
