use cantrip_api::*;
use cantrip_mechanics::{cast_from_outside_your_hand, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile up to one target nonland permanent. For as long as that card remains exiled, its owner may cast it." (CR 406.2,
/// 601.3, 400.7): the permission is the owner's, for the card exiled, at the usual timing and costs, and outlasts the
/// Extortionist. Of a merged permanent it is each card it became (CR 731.3c); an exiled token is no card (CR 111.7).
fn exile_and_its_owner_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile_all(&[permanent]);
    g.end_sentence();
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) && !g.obj(card).token {
            let owner = g.obj(card).owner;
            g.allow_play(card, owner, PlayGrant::CAST);
        }
    }
    Ok(())
}

/// "Whenever another player casts a spell from anywhere other than their hand" (CR 601.2, 603.2): any player but this
/// ability's controller, casting from any zone but their own hand.
fn another_player_casts_a_spell_from_outside_their_hand(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player != me.controller && cast_from_outside_your_hand(q, *spell, *player) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            exile_and_its_owner_may_cast_it,
            "Whenever this creature enters or deals combat damage to a player, exile up to one target nonland permanent. For as long as that card remains exiled, its owner may cast it.",
        )
        .targets(&[targets::NONLAND_PERMANENT.optional()]),
        triggered(
            when_asked(EventMask::SPELL_CAST, another_player_casts_a_spell_from_outside_their_hand),
            |g, item| effects::draw(g, item, 1),
            "Whenever another player casts a spell from anywhere other than their hand, draw a card.",
        ),
    ],
    ..oracle::AERIAL_EXTORTIONIST
};
