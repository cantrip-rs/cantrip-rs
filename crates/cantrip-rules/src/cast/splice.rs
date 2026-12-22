//! Splicing cards onto a spell as it is cast (CR 702.47).

use cantrip_api::pay::{Act, Zones};
use cantrip_api::*;

use crate::pay::offer::can_pay_other;
use crate::targets::slots_satisfiable;
use crate::Cx;

/// The cards in `player`'s hand that could be spliced onto `spell` as it is cast (CR 702.47a): those with splice onto what the
/// spell is, for whose text the choices it requires - its targets, the spell itself never one of them (CR 115.5) - could be made
/// (CR 702.47b), and whose splice cost could be paid (CR 118.3) besides `others`, the costs of the cast announced so far. Each
/// cost is judged alone: a choice of cards whose costs can't be paid together is taken back as they are paid (CR 601.2h).
pub(super) fn onto(cx: &Cx, player: PlayerId, spell: ObjectId, others: &[(CostOrigin, Cost)]) -> Vec<ObjectId> {
    let asker = Asker::spell(spell, player);
    let chars = cx.chars(spell);
    let mut could: Vec<(ObjectId, Cost)> = Vec::new();
    for &card in cx.s().zone(Zone::hand(player)) {
        let def = cx.card(cx.s().obj(card).card);
        if let Some(splice) = &def.splice
            && splice.onto.met_by(chars.types, &chars.subtypes)
            && slots_satisfiable(cx, &asker, def.spell_targets())
        {
            could.push((card, splice.cost));
        }
    }
    let costs = could.clone();
    could.retain(|&(card, cost)| {
        // The costs of a cast are paid in any order (CR 601.2h), so cards may be exiled from the graveyard that another of them
        // put there: whether there are enough is known as they are paid.
        let feeds = |c: &Cost| c.parts.iter().any(|p| p.rule.does.act == Act::Remove && p.rule.does.to.meets(Zones::GRAVEYARD));
        let fed = || others.iter().any(|(_, c)| feeds(c)) || costs.iter().any(|(other, c)| *other != card && feeds(c));
        can_pay_other(cx, spell, player, &cost)
            || cost.parts.iter().all(|p| p.rule.does.from.meets(Zones::GRAVEYARD)) && fed()
    });
    could.into_iter().map(|(card, _)| card).collect()
}
