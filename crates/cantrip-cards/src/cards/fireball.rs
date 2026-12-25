use cantrip_api::*;
use cantrip_mechanics::{strive, targets};
use cantrip_oracle as oracle;

/// "Fireball deals X damage divided evenly, rounded down, among any number of targets": divided as it resolves, among the
/// targets still legal then (CR 608.2b; its rulings), each dealt X divided by how many those are, rounded down, all at once
/// (CR 120.3). With no legal target it deals none.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let legal: Vec<Target> = (0..item.target_count as usize).filter(|&slot| g.target_legal(item, slot)).map(|slot| g.state().target(item, slot)).collect();
    if legal.is_empty() {
        return Ok(());
    }
    // Divided in u32: the targets are a count of objects, which may pass a u16 (RX-1); each share is at most X.
    let each = item.x / count_u32(legal.len());
    if each > 0 {
        let hits: Vec<(ObjectId, Target, u32)> = legal.into_iter().map(|t| (item.object, t, each)).collect();
        g.damage_together(&hits);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)], effect),
    // "This spell costs {1} more to cast for each target beyond the first." (CR 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{1}"))],
    ..oracle::FIREBALL
};
