use cantrip_api::*;
use cantrip_mechanics::{delayed, library, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, choose an opponent at random. Exile the top card of that player's library. Until end of turn,
/// you may play that card and you may spend mana as though it were mana of any color to cast it." (CR 406, 601.3, 609.4b): a land
/// is played by the ordinary land rules. "When you cast a spell this way" is a delayed trigger watching the card exiled (CR
/// 603.7), so it happens though this enchantment has left.
fn exile_a_random_opponents_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let Some(opponent) = library::random_of(g, &opponents) else { return Ok(()) };
    let grant = PlayGrant { any_color: true, lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    for card in library::exile_top_may_play(g, opponent, 1, item.controller, grant) {
        delayed::this_turn_watching(g, item, card);
    }
    Ok(())
}

/// "When you cast a spell this way" (CR 601.2i, 603.2): the spell the watched card became, cast from exile by this card's
/// permission. The spell is the trigger's subject.
fn you_cast_that_card_this_way(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = *event else { return None };
    let this_way = q.history().cast_of(spell).and_then(|cast| cast.granted_by()).is_some_and(|by| by.ability.card == q.card_id(&CARD));
    if player == me.controller && this_way && q.obj(me.source).became == Some(spell) { Fired::about(Target::Object(spell)) } else { None }
}

/// "Its owner loses life equal to its mana value." (CR 202.3e, 608.2h): the mana value it has on the stack, X counted, or had
/// there last (the card's ruling).
fn its_owner_loses_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let (owner, value) = (g.obj(spell).owner, g.mana_value(spell) as i32);
    g.lose_life(owner, value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        exile_a_random_opponents_top_card,
        "At the beginning of your upkeep, choose an opponent at random. Exile the top card of that player's library. Until end of turn, you may play that card and you may spend mana as though it were mana of any color to cast it.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_that_card_this_way),
        its_owner_loses_life,
        "When you cast a spell this way, its owner loses life equal to its mana value.",
    )],
    ..oracle::THE_RUINOUS_POWERS
};
