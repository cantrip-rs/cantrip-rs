use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Lhurgoyf permanent card is put into your graveyard from anywhere other than the battlefield" (CR 603.6c, 110.4a): the
/// card as it is in the graveyard, no token or copy of a spell (CR 108.2). The word Lhurgoyf is read through this card's text (CR 612.2).
fn lhurgoyf_card_is_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, from, to, .. } = *event else { return None };
    if to != Zone::graveyard(me.controller) || from.is(ZoneKind::Battlefield) || !q.obj(new).is_card() {
        return None;
    }
    let card = q.chars(new);
    let lhurgoyf = q.words(me.source).subtype(Subtype::Lhurgoyf);
    if targets::is_permanent_card(&card) && card.has_subtype(lhurgoyf) { Fired::about(Target::Object(new)) } else { None }
}

/// "Put it onto the battlefield" (CR 110.2a, 400.7): under the ability's controller, if the card is still the one that was put there.
fn put_it_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    if is_live(g, card) {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

/// "Create a Tarmogoyf token." A token created by name has the characteristics of the Oracle card of that name (CR 111.11).
fn create_a_tarmogoyf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &super::tarmogoyf::CARD, 1, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, lhurgoyf_card_is_put_into_your_graveyard),
            put_it_onto_the_battlefield,
            "Whenever a Lhurgoyf permanent card is put into your graveyard from anywhere other than the battlefield, put it onto the battlefield.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creatures_you_control_deal_combat_damage_to_a_player),
            create_a_tarmogoyf,
            "Whenever one or more creatures you control deal combat damage to a player, create a Tarmogoyf token.",
        )
        .once_per_batch()
        .batch_by_data(),
    ],
    ..oracle::DISA_THE_RESTLESS
};
