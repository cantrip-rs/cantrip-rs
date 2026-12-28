use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn." (CR 613.1b,
/// 611.2a, 702.10): any creature, one its caster already controls too (the card's ruling); nothing if the target is no
/// longer legal (CR 608.2b). Its Auras and Equipment do not come with it (the ruling).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::gain_control_untap_haste_until_end_of_turn),
    abilities: &[
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::LIMITS_OF_SOLIDARITY
};
