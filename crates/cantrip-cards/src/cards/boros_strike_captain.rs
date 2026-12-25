use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. During any turn you attacked with three or more creatures, you may play that card" (CR
/// 406.1, 305.1, 601.3): the card stays playable for as long as it stays in exile, on this and every later turn you declared
/// three different creatures as attackers, from that declaration on. Whether this creature is one of them, or is still on
/// the battlefield, does not matter.
fn exile_top_play_when_three_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let when = Some(PlayCondition::AttackedWithAtLeastThisTurn(3));
    library::exile_top_may_play(g, you, 1, you, PlayGrant { lands: true, when, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        exile_top_play_when_three_attacked,
        "Whenever this creature and at least two other creatures attack, exile the top card of your library. During any turn you attacked with three or more creatures, you may play that card.",
    )],
    ..oracle::BOROS_STRIKE_CAPTAIN
};
