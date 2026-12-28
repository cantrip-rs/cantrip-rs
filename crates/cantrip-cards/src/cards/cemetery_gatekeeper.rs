use cantrip_api::*;
use cantrip_mechanics::{graveyards, triggers};
use cantrip_oracle as oracle;

/// Whether `played` shares a card type with a card exiled with the source (CR 205.2a, 607.2a). Card types only: supertypes
/// and subtypes are not among them, and a card with several types shares if any one does.
fn shares_a_type_with_the_exiled_card(q: &dyn Query, asker: &Asker, played: ObjectId) -> bool {
    let chars = q.chars(played);
    q.exiled_with(q.linked_to(asker)).into_iter().any(|card| CardType::ALL.into_iter().any(|t| chars.is(t) && q.chars(card).is(t)))
}

/// "Whenever a player plays a land or casts a spell, if it shares a card type with the exiled card" (CR 305.1, 601.2i,
/// 603.2, 603.4): the land played or the spell cast is the subject, its player in the data. A land put onto the battlefield
/// is not played, and a copy of a spell is not cast. The "if" reads the event's object, which only the matcher is told as
/// the ability triggers; it is asked again as the ability resolves.
fn a_player_plays_a_land_or_casts_a_spell(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let (Event::LandPlayed { land: object, player, .. } | Event::SpellCast { spell: object, player, .. }) = *event else { return None };
    shares_a_type_with_the_exiled_card(q, asker, object)
        .then_some(Fired { subject: Target::Object(object), data: [u32::from(player.0), 0] })
}

/// "This creature deals 2 damage to that player": the player who played or cast, whatever has become of the card. The "if"
/// is checked again here (CR 603.4).
fn deal_two_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = g.item_asker(item, item.controller);
    if !item.subject.object().is_some_and(|played| shares_a_type_with_the_exiled_card(g, &asker, played)) {
        return Ok(());
    }
    let player = PlayerId(item.data[0] as u8);
    g.damage_together(&[(item.object, Target::Player(player), 2)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            graveyards::exile_a_card_from_a_graveyard_with_this,
            "When this creature enters, exile a card from a graveyard.",
        ),
        triggered(
            when_asked(EventMask(EventMask::LAND_PLAYED.0 | EventMask::SPELL_CAST.0), a_player_plays_a_land_or_casts_a_spell),
            deal_two_to_that_player,
            "Whenever a player plays a land or casts a spell, if it shares a card type with the exiled card, this creature deals 2 damage to that player.",
        ),
    ],
    ..oracle::CEMETERY_GATEKEEPER
};
