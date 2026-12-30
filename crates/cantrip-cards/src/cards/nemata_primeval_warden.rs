use cantrip_api::*;
use cantrip_mechanics::replacements::{exile_instead_apply, opponents_creature_would_die};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "When you do, ..." (CR 603.12): the reflexive trigger, one for each creature exiled this way: each would die on its own ("a
/// creature").
fn exiled_this_way(g: &mut dyn Game, asker: &Asker, exiled: &[Replaced]) -> Vec<Together> {
    let me = g.card_id(&CARD);
    for _ in exiled {
        g.reflexive_trigger(asker.source, asker.controller, AbilityRef::delayed(me, 0), Target::None);
    }
    Vec::new()
}

/// "Sacrifice a Saproling" (CR 701.21a).
fn is_saproling(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saproling))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{G}").and(sacrifice(1, is_saproling)), effects::this_gets::<2, 2>, "{G}, Sacrifice a Saproling: Nemata gets +2/+2 until end of turn."),
        ability(cost("{1}{B}").and(sacrifice(2, is_saproling)), effects::draw_a_card, "{1}{B}, Sacrifice two Saprolings: Draw a card."),
    ],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        opponents_creature_would_die,
        exile_instead_apply,
        "exiles a creature an opponent controls instead of letting it die, and makes a Saproling",
    )
    .then(exiled_this_way)],
    delayed: &[delayed_trigger(tokens::create_a_saproling, "When you do, create a 1/1 green Saproling creature token.")],
    ..oracle::NEMATA_PRIMEVAL_WARDEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
