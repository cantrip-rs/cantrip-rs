use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Whether `spell` has cascade as it was cast (CR 702.85a): its own cascade ability, or one a static granted it (Imoti grants
/// a delayed cascade). Cascade's ability text is "Cascade", so that is how it is recognized.
fn has_cascade(q: &dyn Query, spell: ObjectId) -> bool {
    q.history().cast_of(spell).is_some_and(|c| {
        c.chars(q).abilities.iter().flatten().any(|&r| q.triggered_ability(r).is_some_and(|t| t.text == "Cascade"))
    })
}

/// "Whenever you cast a spell with cascade" (CR 603.2, 601.2i): a spell cast by this card's owner, read as it was cast. This
/// card's graveyard is where its ability functions, so the source's owner is the one who cast it (CR 113.6m).
fn you_cast_a_spell_with_cascade(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if *player == q.obj(source).owner && has_cascade(q, *spell) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        triggered(
            when(EventMask::SPELL_CAST, you_cast_a_spell_with_cascade),
            effects::return_this_to_hand,
            "Whenever you cast a spell with cascade, return this card from your graveyard to your hand.",
        )
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::AURORA_PHOENIX
};
