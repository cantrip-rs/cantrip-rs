use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next X damage that would be dealt to any target this turn" (CR 615.7). X is the one announced for the ability; its cost
/// counts it twice ({X}{X}, CR 107.3).
fn prevent_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}{X}, {T}"), prevent_x, "{X}{X}, {T}: Prevent the next X damage that would be dealt to any target this turn.")
        .targets(&[targets::ANY])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next X damage that would be dealt to any target this turn.")],
    ..oracle::PANACEA
};
