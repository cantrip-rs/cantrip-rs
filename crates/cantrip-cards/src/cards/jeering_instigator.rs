use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers, your_turn};
use cantrip_oracle as oracle;

/// "If it's your turn" is an intervening "if" (CR 603.4): asked as the creature is turned face up, so an opponent who turns it up
/// on another player's turn gets no trigger, and again as the ability resolves.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{R}")), "Morph {2}{R}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::gain_control_untap_haste_until_end_of_turn,
        "When this creature is turned face up, if it's your turn, gain control of another target creature until end of turn. Untap that creature. It gains haste until end of turn.",
    )
    .condition(your_turn)
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::JEERING_INSTIGATOR
};
