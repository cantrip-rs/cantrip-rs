use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to this creature this turn" (CR 615.1, 611.2a).
fn prevent_all_damage_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::Object(item.object), 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        prevent_all_damage_to_this,
        "Discard a card: Prevent all damage that would be dealt to this creature this turn.",
    )],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to this creature this turn.")],
    ..oracle::TRAINED_PRONGHORN
};
