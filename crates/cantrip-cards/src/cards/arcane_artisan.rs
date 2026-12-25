use cantrip_api::*;
use cantrip_mechanics::{delayed, exile_chosen_from_hand, targets, triggers};
use cantrip_oracle as oracle;

/// "Target player draws a card, then exiles a card from their hand. If a creature card is exiled this way, that player creates a token
/// that's a copy of that card" (CR 608.2c, 707.2): the player chooses among their whole hand, the card drawn too (CR 608.2d), and
/// the token copies the card as it is in exile; a card a replacement sent elsewhere was not exiled (CR 614.6).
fn loot_into_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.draw(player, 1);
    let chosen = exile_chosen_from_hand(g, player, item.object, 1)?;
    let Some(card) = chosen.first().and_then(|&card| g.found_after_move(card)) else { return Ok(()) };
    if g.obj(card).zone.is(ZoneKind::Exile) && g.chars(card).is(CardType::Creature) {
        g.create_token_copies_of(g.copiable_values(card), player, 1)?;
    }
    Ok(())
}

/// "At the beginning of the next end step" (CR 603.7a): the trigger sets up the delayed ability.
fn exile_the_tokens_at_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_next_end_step(g, item, 0, Target::None);
    Ok(())
}

/// "Exile all tokens created with it" (CR 607.2c): those its first ability created that are still on the battlefield, whoever controls
/// them, together. They are looked for as this resolves, so a token an ability on the stack created after this creature left is one
/// of them, as are both tokens of a doubled creation; a copy of such a token is not (the 2018-06-08 rulings).
fn exile_all_tokens_created_with_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creator = AbilityRef { card: g.card_id(&CARD), index: 0 };
    let created: Vec<ObjectId> = g.history().tokens_created_by(g.linked(item), creator).filter(|&id| g.is_on_battlefield(id)).collect();
    g.exile_all(&created);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{U}").and(TAP),
            loot_into_a_copy,
            "{2}{U}, {T}: Target player draws a card, then exiles a card from their hand. If a creature card is exiled this way, that player creates a token that's a copy of that card.",
        )
        .targets(&[targets::PLAYER]),
        triggered(
            triggers::THIS_LEAVES,
            exile_the_tokens_at_next_end_step,
            "When this creature leaves the battlefield, exile all tokens created with it at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(exile_all_tokens_created_with_it, "exile all tokens created with it at the beginning of the next end step.")],
    ..oracle::ARCANE_ARTISAN
};
