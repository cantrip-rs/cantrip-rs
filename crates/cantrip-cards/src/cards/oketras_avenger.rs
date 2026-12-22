use cantrip_api::*;
use cantrip_mechanics::{exert, prevention};
use cantrip_oracle as oracle;

/// "When you do, prevent all combat damage that would be dealt to it this turn." The prevention is the card's first
/// `granted_preventions`, about this creature alone (CR 615.1).
fn prevent_combat_damage_to_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::Object(item.object), 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        prevent_combat_damage_to_it,
        "You may exert this creature as it attacks. When you do, prevent all combat damage that would be dealt to it this turn.",
    )],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt to it this turn.")],
    ..oracle::OKETRAS_AVENGER
};
