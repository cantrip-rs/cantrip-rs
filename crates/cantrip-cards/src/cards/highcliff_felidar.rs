use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, for each opponent, choose a creature with the greatest power among creatures that player
/// controls. Destroy those creatures." (CR 603.2, 701.8a). This creature's controller makes each choice, from the creatures of
/// that opponent with the greatest power (CR 107.1b, 608.2d); the chosen creatures are destroyed together once all are chosen.
fn choose_and_destroy_each_opponents_greatest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    for opponent in opponents {
        let mine: Vec<(ObjectId, i32)> = g
            .permanents_of(opponent)
            .into_iter()
            .filter(|&id| g.chars(id).is(CardType::Creature))
            .map(|id| (id, targets::power_or_last_known(g, id)))
            .collect();
        let Some(greatest) = mine.iter().map(|&(_, p)| p).max() else { continue };
        let eligible: Vec<ObjectId> = mine.iter().filter(|&&(_, p)| p == greatest).map(|&(id, _)| id).collect();
        chosen.extend(choose::select(g, item.controller, item.object, Purpose::Choose, eligible, select::cards(select::exactly(1)))?);
    }
    g.destroy_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        choose_and_destroy_each_opponents_greatest,
        "When this creature enters, for each opponent, choose a creature with the greatest power among creatures that player controls. Destroy those creatures.",
    )],
    ..oracle::HIGHCLIFF_FELIDAR
};
