use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, library, mana};
use cantrip_oracle as oracle;

/// "Exile the top seven cards of your library. Until end of turn, you may cast spells from among them. If this spell was cast
/// from your hand, add ten mana of any one color." Only casting is allowed, so a land among the seven can't be played (CR
/// 305.9). Cast from another player's hand it adds none (CR 109.5, 400.3), nor does a copy of it, which was not cast (CR
/// 707.10).
fn exile_seven_cast_spells_and_add_ten_if_cast_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_may_play(g, item.controller, 7, item.controller, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    g.end_sentence();
    if cast_from_your_hand(g, item.object, item.controller) {
        mana::add_of_any_one_color::<10>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_seven_cast_spells_and_add_ten_if_cast_from_hand),
    ..oracle::APEX_OF_POWER
};
