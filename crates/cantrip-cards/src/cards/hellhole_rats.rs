use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, hand, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target player discards a card. This creature deals damage to that player equal to that card's mana value" (CR 701.9, 202.3): the
/// player chooses the card, and it is read where the discard put it, {X} in its cost counting as 0 (CR 202.3e). With no card discarded,
/// or one hidden where a replacement put it (CR 701.9c), no damage is dealt.
fn discard_then_damage_by_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let chosen = choose_from_hand(g, player, item.object, 1)?;
    let Some(&card) = g.discard_together(&chosen).first() else { return Ok(()) };
    if hand::discarded_chars(&*g, card).is_some() {
        let mana_value = g.mana_value(card);
        g.damage(item.object, Target::Player(player), mana_value);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        discard_then_damage_by_its_mana_value,
        "When this creature enters, target player discards a card. This creature deals damage to that player equal to that card's mana value.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::HELLHOLE_RATS
};
