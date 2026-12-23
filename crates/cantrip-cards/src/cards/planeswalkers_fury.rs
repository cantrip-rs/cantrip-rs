use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals a card at random from their hand. This enchantment deals damage equal to that card's mana value to that
/// player." (CR 701.9b, 701.20a, 202.3): the card stays in the hand. With no card in hand nothing is revealed and no damage is
/// dealt.
fn reveal_at_random_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let shown = cards_at_random_from_hand(g, player, 1);
    let Some(&card) = shown.first() else { return Ok(()) };
    g.reveal(player, &shown);
    g.end_sentence();
    g.damage(item.object, Target::Player(player), g.mana_value(card));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{R}"),
        reveal_at_random_then_damage,
        "{3}{R}: Target opponent reveals a card at random from their hand. This enchantment deals damage equal to that card's mana value to that player. Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    ..oracle::PLANESWALKERS_FURY
};
