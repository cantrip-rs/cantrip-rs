use cantrip_api::*;
use cantrip_mechanics::{choose, library, triggers};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana
/// cost": the walk of `exile_until_nonland`, then the player may cast the card free at any mana value (CR 601.2b, 118.9). The
/// card stays in exile if they decline. Lands exiled on the way stay in exile.
fn exile_and_may_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (_, hit) = library::exile_until_nonland(g, you, None, &|_, _| true);
    let Some(card) = hit else { return Ok(()) };
    choose::may_cast_free_card(g, you, item.object, card, u32::MAX, Purpose::CastFree)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_SECOND_SPELL,
        exile_and_may_cast,
        "Whenever you cast your second spell each turn, exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost.",
    )],
    ..oracle::WANDAS_VISION
};
