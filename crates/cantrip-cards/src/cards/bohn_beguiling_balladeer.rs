use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Each nonland card in your hand without foretell has foretell" is `PlayRule::HandForetell` (CR 702.143a): a card foretold by it stays
/// castable for its foretell cost whatever becomes of Bohn.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::HandForetell],
    abilities: &[triggered(triggers::YOU_CAST_YOUR_SECOND_SPELL, goad::goad_first_target, "Whenever you cast your second spell each turn, goad target creature an opponent controls.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::BOHN_BEGUILING_BALLADEER
};
