use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(Layer::PtDefine, statics::power_is_creatures_you_control, "Sharpshooter Elf's power is equal to the number of creatures you control.").lost_pt(0, 2)],
    abilities: &[triggered(triggers::THIS_ENTERS, effects::this_deals_damage_equal_to_its_power_to_first_target, "When this creature enters, it deals damage equal to its power to target creature with flying an opponent controls.")
        .targets(&[targets::CREATURE_WITH_FLYING_AN_OPPONENT_CONTROLS])],
    ..oracle::SHARPSHOOTER_ELF
};
