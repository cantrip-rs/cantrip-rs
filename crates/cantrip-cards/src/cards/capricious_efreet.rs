use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy one of them at random." (CR 608.2b, 701.8a): one of the targets that are still legal as this resolves, each as likely as
/// another (the ruling).
fn destroy_one_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let legal: Vec<ObjectId> = (0..3).filter_map(|slot| targets::object(g, item, slot)).collect();
    if let Some(unlucky) = library::random_of(g, &legal) {
        g.destroy(unlucky);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        destroy_one_at_random,
        "At the beginning of your upkeep, choose target nonland permanent you control and up to two target nonland permanents you don't control. Destroy one of them at random.",
    )
    .targets(&[targets::NONLAND_PERMANENT_YOU_CONTROL, targets::NONLAND_PERMANENT_YOU_DONT_CONTROL.between(0, 2)])],
    ..oracle::CAPRICIOUS_EFREET
};
