use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of each opponent's library. Until end of turn, you may cast spells from among those exiled cards, and
/// you may spend mana as though it were mana of any color to cast those spells." (CR 406.2, 601.3, 609.4b, 514.2): spells
/// only, so no land is played, each at its own timing.
fn exile_tops_and_may_cast_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = library::each_opponent_exiles_top(g, item.controller, 1);
    g.end_sentence();
    for card in exiled {
        g.allow_play(card, item.controller, PlayGrant { any_color: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        exile_tops_and_may_cast_them,
        "At the beginning of your upkeep, exile the top card of each opponent's library. Until end of turn, you may cast spells from among those exiled cards, and you may spend mana as though it were mana of any color to cast those spells.",
    )],
    ..oracle::STOLEN_STRATEGY
};
