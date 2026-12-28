use cantrip_api::*;
use cantrip_mechanics::{effects, storm, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature you don't control until end of turn. Untap that creature. It gains haste until end of turn"
/// (CR 613.1b, 702.10b). Storm (CR 702.40a) copies it for each spell cast before it this turn.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL], effects::gain_control_untap_haste_until_end_of_turn),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    ..oracle::SPREADING_INSURRECTION
};
