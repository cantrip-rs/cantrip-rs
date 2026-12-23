use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Tap it and up to one target creature an opponent controls. They don't untap during their controllers' next untap steps."
/// (CR 701.26a, 502.3): this creature, if it is still on the battlefield, and the target, if any, are tapped together and held.
fn drag_below(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut permanents: Vec<ObjectId> = Vec::new();
    if g.is_on_battlefield(item.object) {
        permanents.push(item.object);
    }
    permanents.extend(targets::legal_objects(g, item));
    effects::tap_these_and_keep_them_tapped(g, item, &permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        drag_below,
        "Drag Below \u{2014} When this creature enters, tap it and up to one target creature an opponent controls. They don't untap during their controllers' next untap steps.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS.between(0, 1)])],
    ..oracle::DRAGON_TURTLE
};
