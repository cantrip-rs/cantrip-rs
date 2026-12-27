use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Bond of Passion deals 2
/// damage to any other target." (CR 613.1b, 611.2a, 702.10, 120.3): the Act of Treason effect on the first target, then 2 damage to the
/// second. Each does its part if the other is no longer legal. Both are judged once, as the spell begins to resolve (CR 608.2b): the
/// creature changing hands can't make the other target illegal afterwards.
fn take_and_burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let other = g.target_legal(item, 1).then(|| g.state().target(item, 1));
    effects::gain_control_untap_haste(g, item);
    g.end_sentence();
    if let Some(other) = other {
        g.damage(item.object, other, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE, targets::ANY_TARGET_OTHER_THAN_THOSE_CHOSEN], take_and_burn), ..oracle::BOND_OF_PASSION };
