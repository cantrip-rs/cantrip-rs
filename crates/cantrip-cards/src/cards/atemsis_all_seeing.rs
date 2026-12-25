use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Atemsis deals damage to an opponent, you may reveal your hand. If cards with at least six different mana values
/// are revealed this way, that player loses the game" (CR 603.2, 608.2c): the opponent dealt the damage is the player who
/// loses. The hand is revealed only if its controller chooses to; the six counts the distinct mana values among all the
/// cards revealed (CR 202.3), so a hand of six cards that share mana values does not lose.
fn reveal_hand_for_six_mana_values(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.subject.player() else { return Ok(()) };
    if !effects::ask_may_this_card(g, item, Purpose::Reveal)? {
        return Ok(());
    }
    let hand: Vec<ObjectId> = g.hand_of(item.controller).to_vec();
    g.reveal(item.controller, &hand);
    let mut values: Vec<u32> = Vec::new();
    for &card in &hand {
        let value = g.mana_value(card);
        if !values.contains(&value) {
            values.push(value);
        }
    }
    if values.len() >= 6 {
        g.lose_game(opponent);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{U}").and(TAP),
            effects::draw_then_discard::<2, 1>,
            "{2}{U}, {T}: Draw two cards, then discard a card.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
            reveal_hand_for_six_mana_values,
            "Whenever Atemsis deals damage to an opponent, you may reveal your hand. If cards with at least six different mana values are revealed this way, that player loses the game.",
        ),
    ],
    ..oracle::ATEMSIS_ALL_SEEING
};
