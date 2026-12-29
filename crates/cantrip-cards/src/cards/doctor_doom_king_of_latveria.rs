use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Villain you control gains menace until end of turn. It connives." (CR 702.111, 701.50, 608.2b-c): the target illegal,
/// the ability doesn't resolve.
fn menace_then_connive(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(villain) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, villain, Keyword::Menace);
    g.end_sentence();
    cantrip_mechanics::connive(g, villain, item.object)
}

/// "Whenever you discard one or more land cards" is once for the discards made at one time (CR 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DISCARD_A_LAND_CARD,
            effects::each_opponent_loses_2_life,
            "Whenever you discard one or more land cards, each opponent loses 2 life.",
        )
        .once_per_batch(),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            menace_then_connive,
            "At the beginning of combat on your turn, target Villain you control gains menace until end of turn. It connives.",
        )
        .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Villain) }>)]),
    ],
    ..oracle::DOCTOR_DOOM_KING_OF_LATVERIA
};
