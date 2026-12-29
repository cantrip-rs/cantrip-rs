use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Whether `spell`, which `caster` cast, has convoke (CR 702.51a): printed on it, given to it by an effect of a resolved spell or ability
/// ("the next spell you cast this turn has convoke"), or given by a permanent ("creature spells you cast have convoke").
/// Whether a creature was tapped for it is not asked (the ruling).
fn has_convoke(q: &dyn Query, spell: ObjectId, caster: PlayerId) -> bool {
    let (table, chars) = (q.card_table(), q.chars(spell));
    let printed = q.card(chars.card).pay_with.convoke;
    let given = || chars.abilities().any(|a| matches!(table.ability(a), AbilityDef::PayWith(given) if given.with.convoke));
    // Each permanent's own text, though an ability of Kasla's is being read.
    let by_a_permanent = || {
        let _others = q.others_text();
        q.state().battlefield().iter().any(|&source| {
            let mut texts = table.texts(q.state(), q.obj(source));
            texts.any(|c| q.card(c).grants_pay_with.iter().any(|grant| grant(q, source, caster, spell).convoke)) && !q.lost_all_abilities(source)
        })
    };
    printed || given() || by_a_permanent()
}

/// "Whenever you cast another spell that has convoke" (CR 603.2, 601.2i): the spell as it became cast. A copy is not cast.
fn you_cast_another_spell_with_convoke(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && *spell != me.source && has_convoke(q, *spell, *player) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_another_spell_with_convoke),
        effects::scry_then_draw::<2>,
        "Whenever you cast another spell that has convoke, scry 2, then draw a card.",
    )],
    ..oracle::KASLA_THE_BROKEN_HALO
};
