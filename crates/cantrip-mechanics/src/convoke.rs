//! Convoke (CR 702.51) as a quality of a spell: "a spell that has convoke". What convoke does is the engine's (`PayWith::convoke`).

use cantrip_api::*;

/// Whether `spell`, which `caster` cast, has convoke (CR 702.51a): printed on it, given to it by an effect of a resolved spell or
/// ability ("the next spell you cast this turn has convoke"), or given by a permanent ("creature spells you cast have convoke").
/// Whether a creature was tapped for it is not asked (the ruling). Kasla, the Broken Halo, Joyful Stormsculptor and Saint Traft and Rem
/// Karolus ask it.
pub fn spell_has_convoke(q: &dyn Query, spell: ObjectId, caster: PlayerId) -> bool {
    let (table, chars) = (q.card_table(), q.chars(spell));
    let printed = q.card(chars.card).pay_with.convoke;
    let given = || chars.abilities().any(|a| matches!(table.ability(a), AbilityDef::PayWith(given) if given.with.convoke));
    // Each permanent's own text, though an ability of another object is being read (`Query::others_text`).
    let by_a_permanent = || {
        let _others = q.others_text();
        q.state().battlefield().iter().any(|&source| {
            let mut texts = table.texts(q.state(), q.obj(source));
            texts.any(|c| q.card(c).grants_pay_with.iter().any(|grant| grant(q, source, caster, spell).convoke)) && !q.lost_all_abilities(source)
        })
    };
    printed || given() || by_a_permanent()
}
