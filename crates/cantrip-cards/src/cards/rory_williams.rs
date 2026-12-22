use cantrip_api::*;
use cantrip_mechanics::{partner_with, suspend, tokens};
use cantrip_oracle as oracle;

/// "When you cast this spell from anywhere other than exile" (CR 601.2a, 601.2i): this spell's own casting, unless it was cast from
/// exile, for whatever reason it could be cast there: suspend's or another effect's.
fn cast_this_spell_from_anywhere_but_exile(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source && q.obj(source).cast_from != Some(ZoneKind::Exile) => Fired::PLAIN,
        _ => None,
    }
}

/// "Exile it with three time counters on it. It gains suspend. Then investigate." (CR 702.62a, 122.1, 701.16a): the spell, if it is
/// still on the stack (CR 400.7), goes into exile and has suspend for as long as it stays there (CR 611.2a); one that has left the
/// stack stays where it is. The Clue is made either way.
fn exile_it_suspended_then_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spell = item.object;
    if let Some(card) = suspend::exile_with_time_counters(g, spell, 3) {
        g.add_effect(spell, card, EffectKind::AddKeywords(Keywords::of(&[Keyword::Suspend])), Duration::Indefinite);
    }
    tokens::investigate(g, item.controller)
}

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Amy Pond", "Partner with Amy Pond"),
        triggered(
            when_this_spell_is_cast(cast_this_spell_from_anywhere_but_exile),
            exile_it_suspended_then_investigate,
            "The Last Centurion \u{2014} When you cast this spell from anywhere other than exile, exile it with three time counters on it. It gains suspend. Then investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
        ),
    ],
    ..oracle::RORY_WILLIAMS
};
