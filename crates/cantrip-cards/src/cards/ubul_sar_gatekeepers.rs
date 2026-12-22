use cantrip_api::*;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "If you control two or more Gates" (CR 603.4, 608.2c): the Gate subtype read through this card's own text (CR 612), counted over
/// the permanents its controller controls as the ability goes on the stack and again as it resolves.
fn you_control_two_or_more_gates(q: &dyn Query, asker: &Asker) -> bool {
    let gate = lands::word(q, asker.source, lands::sub(Subtype::Gate));
    permanents_with_subtype_you_control(q, asker.controller, gate) >= 2
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_gets::<-2, -2>,
        "When this creature enters, if you control two or more Gates, target creature an opponent controls gets -2/-2 until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
    .condition(you_control_two_or_more_gates)],
    ..oracle::UBUL_SAR_GATEKEEPERS
};
