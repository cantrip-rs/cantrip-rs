use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks a player" (CR 508.1): the trigger is about the player it attacked. Not a planeswalker or
/// battle: those are not players.
fn this_attacks_a_player(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(player), .. } if *attacker == source => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "Exile all cards from that player's hand, then they draw that many cards. You may play lands and cast spells from among the
/// exiled cards for as long as they remain exiled. If you cast a spell this way, you may spend mana as though it were mana of
/// any color to cast it" (CR 406.3, 121.1, 305.1, 601.3): the hand leaves together, face up; the player draws one card for each
/// card exiled; each card that arrived in exile may be played by this ability's controller for as long as it stays there.
fn exile_hand_then_they_draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let exiled: Vec<ObjectId> = g.exile_all(&hand).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
    g.draw(player, exiled.len() as u32);
    g.end_sentence();
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, item.controller, PlayGrant { lands: true, any_color: true, expiry: Expiry::Never, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, this_attacks_a_player),
        exile_hand_then_they_draw_that_many,
        "Whenever this creature attacks a player, exile all cards from that player's hand, then they draw that many cards. You may play lands and cast spells from among the exiled cards for as long as they remain exiled. If you cast a spell this way, you may spend mana as though it were mana of any color to cast it.",
    )],
    ..oracle::ELDER_BRAIN
};
