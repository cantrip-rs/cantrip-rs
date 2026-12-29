use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Any target that was dealt damage this turn" (CR 115.4, 120.2): a creature, planeswalker or battle, or a player, that was
/// dealt some damage this turn, asked of the history as the target is chosen and again as the spell resolves.
fn any_target_dealt_damage(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ANY.filter)(q, asker, t) && q.history().damage_dealt().any(|d| d.target == t && d.amount > 0)
}

/// "Needle Drop deals 1 damage to any target that was dealt damage this turn. Draw a card." (CR 120.1, 121.1, 608.2b): with
/// the target illegal the spell does nothing, the draw included.
fn drop_the_needle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<1>(g, item)?;
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(any_target_dealt_damage)], drop_the_needle), ..oracle::NEEDLE_DROP };
