use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals X damage to any target, where X is the number of permanents you control with oil counters
/// on them." X is counted as the ability resolves (CR 608.2h): each permanent `player` controls on the battlefield with at least
/// one oil counter counts once, however many counters it has (CR 122.1, 109.1). The target is chosen as the ability goes on the
/// stack (CR 601.2c), and damage to it is dealt by this creature (CR 120.3).
fn deal_x_damage_to_any_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.permanents_of(item.controller).into_iter().filter(|&id| g.obj(id).counters(CounterKind::Oil) > 0).count();
    damage_target(g, item, 0, x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        deal_x_damage_to_any_target,
        "When this creature enters, it deals X damage to any target, where X is the number of permanents you control with oil counters on them.",
    )
    .targets(&[targets::ANY])],
    ..oracle::URABRASKS_ANOINTER
};
