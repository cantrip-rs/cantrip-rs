use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers, zone_cast_from};
use cantrip_oracle as oracle;

/// "Noncreature spells you cast from exile have convoke" (CR 702.51a, 601.2f-h) as a `CardDef::grants_pay_with` entry: while the
/// spell is cast, and only while this creature is on the battlefield, whoever's exile zone it was cast from.
fn noncreature_spells_from_exile_have_convoke(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    if q.controller(source) == caster && !q.chars(spell).is(CardType::Creature) && zone_cast_from(q, spell) == Some(ZoneKind::Exile) {
        PayWith { convoke: true, ..PayWith::NONE }
    } else {
        PayWith::NONE
    }
}

/// "You may discard a card. If you do, exile the top two cards of your library, then choose one of them. You may play that card this
/// turn" (CR 701.9a, 701.13a, 514.2).
fn discard_to_exile_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        library::exile_top_choose_one_play_this_turn::<2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    grants_pay_with: &[noncreature_spells_from_exile_have_convoke],
    abilities: &[triggered(
        triggers::YOUR_FIRST_MAIN_PHASE,
        discard_to_exile_two,
        "At the beginning of your first main phase, you may discard a card. If you do, exile the top two cards of your library, then choose one of them. You may play that card this turn.",
    )],
    ..oracle::PARTY_THRASHER
};
