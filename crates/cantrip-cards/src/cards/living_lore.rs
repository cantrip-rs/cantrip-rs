use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new(
    "SacrificeToCastExiledCard",
    "sacrifice this creature to cast the exiled card without paying its mana cost?",
    "Chosen as Living Lore's ability resolves",
    "Sacrifice",
    "Don't",
);

const CAST: Question = Question::new(
    "CastExiledCardFree",
    "cast the exiled card without paying its mana cost?",
    "Chosen as Living Lore's ability resolves",
    "Cast",
    "Don't",
);

/// "As this creature enters, exile an instant or sorcery card from your graveyard" (CR 614.1c, 614.12): a replacement effect, so the
/// choice is made before the creature is on the battlefield. The card is linked to it (CR 607.2b). Not up to one: with no instant or
/// sorcery card in the graveyard nothing is exiled, and the creature is 0/0 and dies (CR 704.5f).
fn as_enters_exile_instant_or_sorcery(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g.state().graveyard_cards(entering.controller).collect();
    let selected = choose::select(g, entering.controller, entering.object, Purpose::Exile, cards, select::instant_or_sorcery_cards(select::exactly(1)))?;
    let link = g.enters_linked(entering);
    g.exile_with(&selected, link, false);
    Ok(())
}

/// "Living Lore's power and toughness are each equal to the exiled card's mana value" (CR 604.3, 613.4a): a characteristic-defining
/// ability over the card linked to it, read through the layers (`chars` and `mana_value` as the card has them).
fn power_and_toughness_are_the_exiled_card_mana_value(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let mana_value = q.exiled_with(q.linked_to(source)).first().map_or(0, |&card| {
        let card_chars = q.chars(card);
        q.mana_value(card, &card_chars)
    });
    chars.power = Some(mana_value as i32);
    chars.toughness = Some(mana_value as i32);
}

/// "Whenever this creature deals combat damage, you may sacrifice it. If you do, you may cast the exiled card without paying its mana
/// cost" (CR 603.2, 608.2d, 601.2): the sacrifice is asked as the ability resolves, and the exiled card is cast free only if it was
/// made.
fn sacrifice_then_cast_the_exiled_card_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !(g.can_sacrifice(you, item.object) && ask_may(g, you, item.object, Purpose::Ask(&SACRIFICE))?) {
        return Ok(());
    }
    if g.sacrifice(you, &[item.object]).is_empty() {
        return Ok(());
    }
    g.end_sentence();
    let link = g.linked(item);
    let exiled = g.exiled_with(link);
    for card in exiled {
        choose::may_cast_free_card(g, you, item.object, card, u32::MAX, Purpose::Ask(&CAST))?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(as_enters_exile_instant_or_sorcery),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_the_exiled_card_mana_value,
        "Living Lore's power and toughness are each equal to the exiled card's mana value.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        triggers::THIS_DEALS_COMBAT_DAMAGE,
        sacrifice_then_cast_the_exiled_card_free,
        "Whenever this creature deals combat damage, you may sacrifice it. If you do, you may cast the exiled card without paying its mana cost.",
    )
    // Once for the damage it deals at one time, however many creatures it is dealt to (CR 510.2, 603.2c).
    .once_per_batch()],
    ..oracle::LIVING_LORE
};
