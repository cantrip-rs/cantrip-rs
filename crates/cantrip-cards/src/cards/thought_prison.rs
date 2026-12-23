use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets, triggers};
use cantrip_oracle as oracle;

fn nonland(q: &dyn Query, card: ObjectId) -> bool {
    !q.chars(card).is(CardType::Land)
}

/// "You may have target player reveal their hand. If you do, choose a nonland card from it and exile that card" (CR 701.20a, 607.2a,
/// 608.2d): with no nonland card there nothing is exiled.
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(());
    }
    let chosen = hand::choose_from_revealed_hand_of_kind(g, item, player, Purpose::Exile, "nonland", nonland)?;
    g.exile_with(&chosen, g.linked(item), false);
    Ok(())
}

/// "Whenever a player casts a spell that shares a color or mana value with the exiled card" (CR 603.2, 105.2, 202.3): once for a spell
/// that shares both. A spell's X counts as chosen (CR 202.3e). About the player.
fn a_spell_like_the_exiled_card_is_cast(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    let shares = |card: ObjectId| q.chars(*spell).colors.intersects(q.chars(card).colors) || q.mana_value(*spell) == q.mana_value(card);
    if q.exiled_with(q.linked_to(asker)).into_iter().any(shares) { Fired::about(Target::Player(*player)) } else { None }
}

fn deal_two_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            imprint,
            "Imprint \u{2014} When this artifact enters, you may have target player reveal their hand. If you do, choose a nonland card from it and exile that card.",
        )
        .targets(&[targets::PLAYER]),
        triggered(
            when_asked(EventMask::SPELL_CAST, a_spell_like_the_exiled_card_is_cast),
            deal_two_to_that_player,
            "Whenever a player casts a spell that shares a color or mana value with the exiled card, this artifact deals 2 damage to that player.",
        ),
    ],
    ..oracle::THOUGHT_PRISON
};
