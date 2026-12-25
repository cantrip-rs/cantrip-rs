use cantrip_api::*;
use cantrip_mechanics::{prevention, rampage};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, prevent all combat damage that would be dealt this turn" (CR 509.3c, 615.1): a
/// triggered ability, so the prevention is made with the card's `COMBAT_DAMAGE` as its `granted_preventions` entry 0.
fn prevent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_this_turn(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        prevent,
        "Whenever this creature becomes blocked, prevent all combat damage that would be dealt this turn.",
    )],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::LEERY_FOGBEAST
};
