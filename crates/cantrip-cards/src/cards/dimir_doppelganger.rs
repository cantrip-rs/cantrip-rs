use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Exile target creature card from a graveyard. This creature becomes a copy of that card, except it has this ability" (CR 115.1,
/// 707.2, 707.9a): the card's copiable values are read where it was, in the graveyard (CR 608.2h), before it is exiled (CR 400.7
/// makes the exiled card a new object), and this ability is added so a later copy has it too. The copy states no duration, so it
/// lasts (CR 611.2a). With the target gone nothing happens (CR 608.2b). The copy keeps no counters (CR 707.2).
fn exile_and_become_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let copied = g.copiable_values(card);
    let values = copied.with_ability(item.ability);
    g.exile_all(&[card]);
    g.become_copy(item.object, item.object, copied, values, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}{B}"),
        exile_and_become_copy,
        "{1}{U}{B}: Exile target creature card from a graveyard. This creature becomes a copy of that card, except it has this ability.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::DIMIR_DOPPELGANGER
};
