use cantrip_api::*;
use cantrip_mechanics::{copy, freerunning, lands, partner_with, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Assassin card or card with freerunning from your graveyard" (CR 115.1, 205.3m, 702.173a), "Assassin" read through Jacob's
/// words (CR 612.2).
fn assassin_or_freerunning_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[])
        && matches!(t, Target::Object(id)
            if q.chars(id).has_subtype(lands::word(q, asker.source, lands::sub(Subtype::Assassin))) || freerunning::has_freerunning(q, id))
}

/// "Exile [it]. If you do, copy it. You may cast the copy." (CR 400.7, 707.12, 608.2g): the copy is of the card in exile, cast as the
/// ability resolves with its costs paid, its mana cost or an alternative cost it has; one not cast ceases to exist (CR 707.10a).
fn exile_it_and_may_cast_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    if g.obj(exiled).zone.is(ZoneKind::Exile) {
        copy::may_cast_a_copy_paying_costs(g, item.controller, exiled)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Evie Frye", "Partner with Evie Frye (When this creature enters, target player may put Evie into their hand from their library, then shuffle.)"),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Assassin) }>),
            exile_it_and_may_cast_a_copy,
            "Whenever one or more Assassins you control deal combat damage to a player, exile up to one target Assassin card or card with freerunning from your graveyard. If you do, copy it. You may cast the copy.",
        )
        .sums_per_subject()
        .targets(&[up_to_one(assassin_or_freerunning_card)]),
    ],
    ..oracle::JACOB_FRYE
};
