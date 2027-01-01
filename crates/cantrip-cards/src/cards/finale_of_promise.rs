use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Target instant card ... from your graveyard ... with mana value X or less" (CR 115.1, 107.3a, 202.3).
fn instant_card_within_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard_with_mana_value_at_most(q, asker, t, &[CardType::Instant], q.obj(asker.source).x)
}

fn sorcery_card_within_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard_with_mana_value_at_most(q, asker, t, &[CardType::Sorcery], q.obj(asker.source).x)
}

/// "You may cast [them] without paying their mana costs. If a spell cast this way would be put into your graveyard, exile it instead. If X
/// is 10 or more, copy each of those spells twice. You may choose new targets for the copies." (CR 608.2b, 608.2g, 118.9, 614.1a, 707.10c): the
/// targets still legal are offered one at a time, in the order the caster likes, a split card that is both targets only once (the
/// rulings). "Those spells" are the ones cast, and all their copies go on the stack in any order.
fn cast_them_and_copy_each_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut cards = targets::legal_objects(g, item);
    cards.dedup();
    let terms = CastTerms { instead: Some(ManaCost::ZERO), exile_instead: ExileInstead::Spell, ..CastTerms::default() };
    choose::cast_up_to_among(g, item.controller, item.object, Purpose::CastFree, &cards, cards.len(), terms, |_, _, _| true)?;
    g.end_sentence();
    if item.x >= 10 {
        let spells: Vec<ObjectId> = cards.iter().filter_map(|&card| g.obj(card).became).filter(|&spell| g.obj(spell).zone.is(ZoneKind::Stack)).collect();
        g.copy_spells_times(&spells, item.controller, true, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            target(instant_card_within_x).optional().labelled("Instant card to cast"),
            target(sorcery_card_within_x).optional().labelled("Sorcery card to cast"),
        ],
        cast_them_and_copy_each_twice,
    ),
    ..oracle::FINALE_OF_PROMISE
};
