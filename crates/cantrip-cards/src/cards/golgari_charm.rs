use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Choose one" (CR 700.2): each mode is one of the three printed, with its own target where it has one (CR 700.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::all_creatures_get::<-1, -1>, "All creatures get -1/-1 until end of turn."),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(regenerate::each_creature_you_control, "Regenerate each creature you control."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::GOLGARI_CHARM };
