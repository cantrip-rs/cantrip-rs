//! Splicing cards onto a spell as it is cast (CR 702.47).

use cantrip_api::*;

use crate::targets::slots_satisfiable;
use crate::Cx;

/// The cards in `player`'s hand that could be spliced onto `spell` as it is cast (CR 702.47a): those with splice onto what the
/// spell is, for whose text the choices it requires - its targets, the spell itself never one of them (CR 115.5) - could be made
/// (CR 702.47b).
pub(super) fn onto(cx: &Cx, player: PlayerId, spell: ObjectId) -> Vec<ObjectId> {
    if !cx.chars(spell).has_subtype(Subtype::Arcane) {
        return Vec::new();
    }
    let asker = Asker::spell(spell, player);
    let could = |&card: &ObjectId| {
        let def = cx.card(cx.s().obj(card).card);
        def.splice.is_some() && slots_satisfiable(cx, &asker, def.spell_targets())
    };
    cx.s().zone(Zone::hand(player)).iter().copied().filter(could).collect()
}
