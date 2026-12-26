use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{R}")),
    abilities: &[triggered(THIS_ENTERS, effects::gain_control_untap_haste_until_end_of_turn, "When this creature enters, if it was kicked, gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.")
        .targets(&[targets::CREATURE])
        .condition(kicker::was_kicked)],
    ..oracle::KELDON_OVERSEER
};
