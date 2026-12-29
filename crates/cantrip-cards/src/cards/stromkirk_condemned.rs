use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card: Vampires you control get +1/+1 until end of turn. Activate only once each turn." (CR 602.2, 118.3, 611.2c):
/// the Vampires this player controls as the ability resolves get +1/+1 until the end of the turn, this creature among them;
/// Vampires that enter later are not affected (the card's ruling). The activation limit is `once_each_turn`.
fn vampires_you_control_get_plus_one_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::subtype_you_control_get(g, item, Subtype::Vampire, 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        vampires_you_control_get_plus_one_plus_one,
        "Discard a card: Vampires you control get +1/+1 until end of turn. Activate only once each turn.",
    )
    .once_each_turn()],
    ..oracle::STROMKIRK_CONDEMNED
};
