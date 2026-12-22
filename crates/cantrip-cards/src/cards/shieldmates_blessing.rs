use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 3 damage that would be dealt to any target this turn" (CR 615.7): a shield of 3 on the target, used up 1
/// for each 1 damage it prevents, from any source, until end of turn.
fn shield_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], shield_three),
    granted_preventions: &[
        prevention::ANY_DAMAGE.text("Prevent the next 3 damage that would be dealt to any target this turn."),
    ],
    ..oracle::SHIELDMATES_BLESSING
};
