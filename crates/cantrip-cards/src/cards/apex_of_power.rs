use cantrip_api::*;
use cantrip_mechanics::{library, mana};
use cantrip_oracle as oracle;

/// "Exile the top seven cards of your library. Until end of turn, you may cast spells from among them. If this spell was cast
/// from your hand, add ten mana of any one color." Only casting is allowed, so a land among the seven can't be played (CR
/// 305.9). Where the spell was cast from is read from the spell itself, so a copy of it, which was not cast (CR 707.10), adds no
/// mana.
fn exile_seven_cast_spells_and_add_ten_if_cast_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_may_play(g, item.controller, 7, item.controller, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    g.end_sentence();
    if g.obj(item.object).cast_from == Some(ZoneKind::Hand) {
        mana::add_of_any_one_color::<10>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_seven_cast_spells_and_add_ten_if_cast_from_hand),
    ..oracle::APEX_OF_POWER
};
