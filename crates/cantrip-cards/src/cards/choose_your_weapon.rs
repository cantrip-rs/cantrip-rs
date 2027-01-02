use cantrip_api::*;
use cantrip_mechanics::{double, effects, targets};
use cantrip_oracle as oracle;

/// "Choose one" (CR 700.2): doubling is CR 701.10, Archery is damage from this spell.
static MODAL: ModalDef = modes(&[
    mode(double::target_creatures_power_and_toughness, "Two-Weapon Fighting \u{2014} Double target creature's power and toughness until end of turn.")
        .targets(&[targets::CREATURE]),
    mode(effects::damage_first_target::<5>, "Archery \u{2014} This spell deals 5 damage to target creature with flying.")
        .targets(&[targets::CREATURE_WITH_FLYING]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CHOOSE_YOUR_WEAPON };
