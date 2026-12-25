use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, choose, targets, tokens, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast your first spell during each of your turns" (CR 603.2, 601.2i): the first spell its controller cast this turn, cast
/// while they are the active player.
fn first_spell_you_cast_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::spell_you_cast_during_your_turn(q, me, event)?;
    triggers::first_spell_you_cast(q, me, event)
}

/// "Exile the top card of target opponent's library and create a Treasure token. Then you may cast the exiled card without paying its mana
/// cost if it's a spell with mana value less than the number of artifacts you control. If you don't cast it this way, you may cast it this
/// turn." (CR 608.2b-c, 608.2g, 118.9): with the target no longer legal nothing happens, no Treasure either; with that library empty there
/// is still a Treasure. The new Treasure is among the artifacts counted. Later in the turn the card is cast for its costs and at its usual
/// times, a land never.
fn exile_theirs_make_a_treasure_and_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let exiled = top_of_library(g, opponent, 1).first().map(|&card| g.exile(card));
    tokens::create_treasure(g, you)?;
    let Some(card) = exiled.filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)) else { return Ok(()) };
    let cast = match artifacts_you_control(g, you).checked_sub(1) {
        Some(most) => choose::may_cast_free_card(g, you, item.object, card, most as u32, Purpose::CastFree)?,
        None => false,
    };
    if !cast {
        g.allow_play(card, you, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, first_spell_you_cast_during_your_turn),
        exile_theirs_make_a_treasure_and_may_cast_it,
        "Whenever you cast your first spell during each of your turns, exile the top card of target opponent's library and create a Treasure token. Then you may cast the exiled card without paying its mana cost if it's a spell with mana value less than the number of artifacts you control. If you don't cast it this way, you may cast it this turn.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::RASHMI_AND_RAGAVAN
};
