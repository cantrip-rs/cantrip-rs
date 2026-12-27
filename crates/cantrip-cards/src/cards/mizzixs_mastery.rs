use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Exile target card that's an instant or sorcery from your graveyard. For each card exiled this way, copy it, and you may cast
/// the copy without paying its mana cost. Exile Mizzix's Mastery." Overloaded (CR 702.96a), each such card in your graveyard is
/// exiled, all at once. The copies are made together in exile (CR 707.12a) and cast one at a time, in any order, as this resolves
/// (CR 608.2g); one not cast ceases to exist (CR 707.10a, 704.5e). This spell exiles itself last (CR 608.2c), so the copies cast
/// are on the stack by then.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = if item.way == WAY_OVERLOAD {
        let instant_or_sorcery = |id: &ObjectId| g.chars(*id).is(CardType::Instant) || g.chars(*id).is(CardType::Sorcery);
        g.graveyard_of(item.controller).into_iter().filter(instant_or_sorcery).collect()
    } else {
        targets::object(g, item, 0).into_iter().collect()
    };
    let exiled = g.exile_all(&cards);
    g.end_sentence();
    let copies: Vec<ObjectId> = exiled.into_iter().filter_map(|card| g.create_copy_in_exile(card, item.controller)).collect();
    choose::cast_any_number_free(g, item.controller, item.object, &copies)?;
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD], effect),
    overload: Some(mana("{5}{R}{R}{R}")),
    ..oracle::MIZZIXS_MASTERY
};
