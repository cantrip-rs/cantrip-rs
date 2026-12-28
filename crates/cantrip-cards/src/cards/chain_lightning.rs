use cantrip_api::*;
use cantrip_mechanics::{copy, damage_target, targets};
use cantrip_oracle as oracle;

/// "Chain Lightning deals 3 damage to any target. Then that player or that permanent's controller may pay {R}{R}. If the
/// player does, they may copy this spell and may choose a new target for that copy." Paying and copying are two choices
/// (CR 707.10, 707.10c): a player who has paid may still decline the copy. A target that has become illegal makes the
/// whole spell fizzle (CR 608.2b), so nobody is offered the chain.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 3);
    let target = item.target(0);
    let Some(copier) = target.player().or_else(|| target.object().map(|id| g.controller(id))) else { return Ok(()) };
    copy::may_pay_then_may_copy_this_spell(g, item, copier, cost("{R}{R}"))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    ..oracle::CHAIN_LIGHTNING
};
