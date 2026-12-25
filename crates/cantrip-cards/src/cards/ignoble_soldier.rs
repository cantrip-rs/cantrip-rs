use cantrip_api::*;
use cantrip_mechanics::{prevention, rampage};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, prevent all combat damage that would be dealt by it this turn" (CR 509.3c, 615.1).
/// The prevention is about this creature, so it is made on it (`this_turn` with no other object) and lists
/// `COMBAT_DAMAGE_DEALT_BY` as its `granted_preventions` entry 0.
fn prevent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        prevent,
        "Whenever this creature becomes blocked, prevent all combat damage that would be dealt by it this turn.",
    )],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY.text("Prevent all combat damage that would be dealt by it this turn.")],
    ..oracle::IGNOBLE_SOLDIER
};
