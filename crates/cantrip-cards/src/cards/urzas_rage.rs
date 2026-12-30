use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Urza's Rage deals 3 damage to any target. If this spell was kicked, instead it deals 10 damage to that permanent or player and
/// the damage can't be prevented" (CR 608.2c, 615.12, 702.33). "Can't be countered" is the card's own keyword in the Oracle text.
fn three_or_ten_unpreventable(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        let target = g.state().target(item, 0);
        g.damage_together_unpreventable(&[(item.object, target, 10)]);
        return Ok(());
    }
    effects::damage_first_target::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{8}{R}")),
    spell: spell(&[targets::ANY], three_or_ten_unpreventable),
    ..oracle::URZAS_RAGE
};
