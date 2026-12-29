use cantrip_api::*;
use cantrip_mechanics::{choose, library, select};
use cantrip_oracle as oracle;

/// "I — Exile an instant or sorcery card from each graveyard." (CR 608.2c, 607.2a): this ability's controller chooses one from
/// each graveyard that has one, in turn order, and they are exiled together, with this Saga.
fn exile_one_from_each_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen = Vec::new();
    for player in players {
        let cards: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&card| library::instant_or_sorcery_card(g, card)).collect();
        chosen.extend(choose::select(g, you, item.object, Purpose::Exile, cards, select::cards(select::exactly(1)))?);
    }
    g.exile_with(&chosen, g.linked(item), false);
    Ok(())
}

/// "II, III, IV — Add {R} for each lore counter on this Saga. You may cast an instant or sorcery card exiled with this Saga, and
/// mana of any type can be spent to cast that spell." (CR 608.2g-h, 609.4b): the counters as they are as the ability resolves (a
/// Saga that has left as it last was); the card is cast during the resolution, for its cost (ruling 2025-06-06). It uses the
/// stack and is no mana ability.
fn add_red_and_may_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lore = g.obj(item.object).counters(CounterKind::Lore).max(0) as u32;
    if lore > 0 {
        g.add_mana(item.controller, Mana::R, lore);
    }
    g.end_sentence();
    let exiled: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter(|&card| library::instant_or_sorcery_card(g, card)).collect();
    let terms = CastTerms { any_type: true, ..CastTerms::default() };
    choose::cast_up_to_among(g, item.controller, item.object, Purpose::Cast, &exiled, 1, terms, |_, _, _| true)
}

const CHAPTER_II_TO_IV: &str = "II, III, IV — Add {R} for each lore counter on this Saga. You may cast an instant or sorcery card exiled with this Saga, and mana of any type can be spent to cast that spell.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, exile_one_from_each_graveyard, "I — Exile an instant or sorcery card from each graveyard."),
        chapter(2, add_red_and_may_cast, CHAPTER_II_TO_IV),
        chapter(3, add_red_and_may_cast, CHAPTER_II_TO_IV),
        chapter(4, add_red_and_may_cast, CHAPTER_II_TO_IV),
    ],
    ..oracle::SUMMON_ESPER_VALIGARMANDA
};
