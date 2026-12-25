use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "Choose up to one creature. Destroy the rest." (CR 608.2c, 701.8a): the creature is chosen as the spell resolves, any player's
/// and untargeted; with none chosen every creature is destroyed.
fn destroy_all_but_up_to_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let rule = select::Selection::of(select::up_to(1), &[select::CREATURE]).called("creature");
    let kept = choose::select(g, item.controller, item.object, Purpose::Choose, creatures.clone(), rule)?;
    let doomed: Vec<ObjectId> = creatures.into_iter().filter(|c| !kept.contains(c)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_but_up_to_one),
    ..oracle::DUNEBLAST
};
