use cantrip_api::*;
use cantrip_mechanics::attach::equip_cost;
use cantrip_mechanics::{pump, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as this Equipment is attached to a creature, you don't lose the game for having 0 or less life." (CR 104.3b,
/// 704.5a): only that loss, and only while what it is attached to is a creature, whoever controls it.
fn no_loss_for_life_while_attached(q: &dyn Query, asker: &Asker, player: PlayerId, reason: LossReason) -> bool {
    statics::you_cant_lose_from_life(q, asker, player, reason)
        && q.attached_to(asker.source).is_some_and(|host| q.chars(host).is(CardType::Creature))
}

/// "Whenever equipped creature attacks, draw a card and reveal it. The creature gets +X/+X until end of turn and you lose X
/// life, where X is that card's mana value." (CR 121.6c, 701.20a, 202.3): a draw that was replaced, or had no card to draw,
/// revealed nothing, so nothing follows (the ruling). The creature is the one that attacked, whoever controls it.
fn draw_and_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let drawn = g.draw_with_receipt(item.controller, 1);
    g.reveal(item.controller, &drawn);
    g.end_sentence();
    let (Some(&card), Target::Object(creature)) = (drawn.first(), item.subject) else { return Ok(()) };
    let x = g.mana_value(card) as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, x);
        g.lose_life(item.controller, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    loss_rules: &[no_loss_for_life_while_attached],
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS_SUBJECT,
            draw_and_reveal,
            "Whenever equipped creature attacks, draw a card and reveal it. The creature gets +X/+X until end of turn and you lose X life, where X is that card's mana value.",
        ),
        equip_cost(discard_cards(1), "Equip\u{2014}Discard a card."),
    ],
    ..oracle::PACT_WEAPON
};
