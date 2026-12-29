use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "For each different power among creatures on the battlefield, choose a creature with that power. Destroy each creature not chosen
/// this way" (CR 608.2d, 701.8a): the spell's controller chooses one creature of each power, without targeting it, from the lowest
/// power up, any player's; one alone with its power is the only answer to its question. The rest are destroyed at once.
fn keep_one_of_each_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g);
    let power = |g: &dyn Game, id: ObjectId| g.chars(id).power.unwrap_or(0);
    let mut powers: Vec<i32> = doomed.iter().map(|&id| power(g, id)).collect();
    powers.sort_unstable();
    powers.dedup();
    for each in powers {
        let with_it: Vec<ObjectId> = doomed.iter().copied().filter(|&id| power(g, id) == each).collect();
        let rule = select::Selection::of(select::as_many_as_can(1), &[]).called("creature");
        let chosen = choose::select(g, item.controller, item.object, Purpose::Keep, with_it, rule)?;
        doomed.retain(|id| !chosen.contains(id));
    }
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], keep_one_of_each_power), ..oracle::CELESTIAL_JUDGMENT };
