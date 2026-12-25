use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. During any turn you attacked with this creature, you may play that card" (CR 406,
/// 305.1, 601.3): the card stays playable for as long as it stays in exile, on each turn you declared this creature as an
/// attacker, from the declaration on. "This creature" is this object (CR 400.7): one that left and came back is another.
fn exile_top_play_when_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let when = Some(PlayCondition::AttackedWithThis(item.object));
    library::exile_top_may_play(g, you, 1, you, PlayGrant { lands: true, when, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_top_play_when_attacked,
        "When this creature enters, exile the top card of your library. During any turn you attacked with this creature, you may play that card.",
    )],
    ..oracle::GOBLIN_RESEARCHER
};
