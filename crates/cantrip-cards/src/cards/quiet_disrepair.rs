use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, choose one — • Destroy enchanted permanent. • You gain 2 life." (CR 700.2, 603.2): the mode is
/// chosen as the trigger goes on the stack, and the chosen mode is the one that happens. "Destroy enchanted permanent" is the
/// Aura's attachment destroyed as the ability resolves (CR 701.8a, 608.2h), the same as "destroy enchanted land" for any permanent.
static MODES: ModalDef = modes(&[
    mode(attach::destroy_enchanted_land, "Destroy enchanted permanent."),
    mode(effects::gain_life_amount::<2>, "You gain 2 life."),
]);

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::ARTIFACT_OR_ENCHANTMENT),
    abilities: &[modal_triggered(
        YOUR_UPKEEP,
        &MODES,
        "At the beginning of your upkeep, choose one \u{2014} \u{2022} Destroy enchanted permanent. \u{2022} You gain 2 life.",
    )],
    ..oracle::QUIET_DISREPAIR
};
