use cantrip_api::*;
use cantrip_mechanics::{choose, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile a nonland card. You may cast the exiled card without paying its mana
/// cost if it's a spell with mana value less than or equal to Ryan's power. Put the exiled cards not cast this way on the bottom
/// of your library in a random order." The cast is made as the ability resolves (CR 608.2g), and only as a spell whose own mana
/// value is small enough (CR 118.9, 601.2b). Ryan's power is read then, or as Ryan last existed on the battlefield (CR 608.2h).
fn exile_and_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (exiled, nonland) = library::exile_until_nonland(g, you, None, &|_, _| true);
    if let Some(card) = nonland
        && let Ok(power) = u32::try_from(targets::power_or_last_known(g, item.object))
    {
        choose::may_cast_free_card(g, you, item.object, card, power, Purpose::CastFree)?;
    }
    library::rest_of_exiled_to_bottom_in_random_order(g, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        exile_and_cast,
        "Whenever Ryan attacks, exile cards from the top of your library until you exile a nonland card. You may cast the exiled card without paying its mana cost if it's a spell with mana value less than or equal to Ryan's power. Put the exiled cards not cast this way on the bottom of your library in a random order.",
    )],
    ..oracle::RYAN_SINCLAIR
};
