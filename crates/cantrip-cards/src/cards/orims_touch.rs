use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 2 damage that would be dealt to any target this turn. If this spell was kicked, prevent the next 4 damage that
/// would be dealt to that permanent or player this turn instead." (CR 615.7, 702.33e): one shield, of 4 instead of 2 if kicked.
fn shield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (index, amount) = if item.kicked > 0 { (1, 4) } else { (0, 2) };
    prevention::next_damage_to_target(g, item, 0, index, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}")),
    spell: spell(&[targets::ANY], shield),
    granted_preventions: &[
        prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to any target this turn."),
        prevention::ANY_DAMAGE.text("If this spell was kicked, prevent the next 4 damage that would be dealt to that permanent or player this turn instead."),
    ],
    ..oracle::ORIMS_TOUCH
};
