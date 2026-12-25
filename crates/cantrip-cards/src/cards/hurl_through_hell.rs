use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Exile target creature. Until the end of your next turn, you may cast that card and you may spend mana as though it were mana of
/// any color to cast that spell" (CR 609.4b): the permission is for the card the creature becomes in exile (CR 400.7).
/// Mana of any color doesn't pay {C}, which needs colorless mana (CR 107.4c).
fn exile_and_may_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile_all(&[creature]);
    g.end_sentence();
    for card in exiled {
        g.allow_play(card, item.controller, PlayGrant { any_color: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_and_may_cast),
    ..oracle::HURL_THROUGH_HELL
};
