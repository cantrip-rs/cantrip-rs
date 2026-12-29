use cantrip_api::*;
use cantrip_mechanics::{choose, copy, library, players, select};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts an instant or sorcery spell" (CR 601.2i, 603.2): a spell cast, not one copied. It is about the
/// spell, and `data[0]` the opponent who cast it ("they").
fn an_opponent_casts_an_instant_or_sorcery(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = *event else { return None };
    if q.state().opponents(me.controller).any(|o| o == player) && library::instant_or_sorcery_card(q, spell) {
        Some(Fired { subject: Target::Object(spell), data: [u32::from(player.0), 0] })
    } else {
        None
    }
}

const PAY_OR_THEY_COPY: Question = Question::new("CopySpell", "pay {cost}?", "If you don't, your opponent may copy your spell", "Pay {cost}", "Don't pay");

/// "... they may pay {2}. If they don't, you may copy that spell. You may choose new targets for the copy." (CR 118.12a, 707.10):
/// the caster decides first, as the ability resolves; a spell that has left the stack is copied as it last was there (CR 608.2h).
fn copy_unless_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payer = PlayerId(item.data[0] as u8);
    if !g.may_pay(g.item_asker(item, payer), item.object, cost("{2}"), &PAY_OR_THEY_COPY)? {
        copy::may_copy_the_cast_spell(g, item)?;
    }
    Ok(())
}

/// "A land card and/or an instant or sorcery card": up to one of each.
fn land_and_or_instant_or_sorcery(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_of_each(
        choice,
        |card| q.chars(card).is(CardType::Land),
        |card| library::instant_or_sorcery_card(q, card),
    )
}

const LAND_AND_OR_INSTANT: select::Selection = select::Selection::of(select::up_to(2), &[cantrip_api::select::part(&(land_and_or_instant_or_sorcery as SelectFn), 0, "one of each")])
    .called("land card and/or an instant or sorcery card");

/// "Each player looks at the top five cards of their library and may reveal a land card and/or an instant or sorcery card from
/// among them. Each player puts the cards they revealed this way into their hand and the rest on the bottom of their library in a
/// random order. Each player gains 3 life." (CR 101.4, 701.20a): each in turn order chooses and reveals knowing the choices before
/// them (ruling 2021-04-16), then the cards go to hands together, the rest to the bottom, and the life is gained.
fn explore_the_vastlands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let mut looks: Vec<(PlayerId, Vec<ObjectId>, Vec<ObjectId>)> = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let looked = cantrip_mechanics::top_of_library(g, player, 5);
        g.look_at(player, &looked);
        let shown = choose::select(g, player, item.object, Purpose::PutIntoHand, looked.clone(), LAND_AND_OR_INSTANT)?;
        if !shown.is_empty() {
            g.reveal(player, &shown);
        }
        looks.push((player, looked, shown));
        Ok(())
    })?;
    let taken: Vec<ObjectId> = looks.iter().flat_map(|(_, _, shown)| shown.iter().copied()).collect();
    if !taken.is_empty() {
        g.return_to_hand_revealed(&taken);
    }
    g.end_sentence();
    for (player, looked, _) in &looks {
        library::rest_to_bottom_in_random_order(g, *player, looked);
    }
    g.end_sentence();
    instruction(g, |g| {
        for player in order {
            g.gain_life(player, 3);
        }
    });
    Ok(())
}

pub static EXPLORE_THE_VASTLANDS: CardDef = CardDef { spell: spell(&[], explore_the_vastlands), ..oracle::EXPLORE_THE_VASTLANDS };

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, an_opponent_casts_an_instant_or_sorcery),
        copy_unless_paid,
        "Whenever an opponent casts an instant or sorcery spell, they may pay {2}. If they don't, you may copy that spell. You may choose new targets for the copy.",
    )],
    back: Some(&EXPLORE_THE_VASTLANDS),
    ..oracle::WANDERING_ARCHAIC
};

pub static EXTRA: &[&CardDef] = &[&EXPLORE_THE_VASTLANDS];
