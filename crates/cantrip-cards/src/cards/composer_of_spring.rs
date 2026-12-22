use cantrip_api::*;
use cantrip_mechanics::{effects, hand, triggers};
use cantrip_oracle as oracle;

/// "Whenever an enchantment you control enters, you may put a land card from your hand onto the battlefield tapped. If you control
/// six or more enchantments, instead you may put a creature or land card from your hand onto the battlefield tapped." The
/// condition is read as the ability resolves (CR 608.2c), so the enchantment that entered counts. Put tapped, not played (CR 305.4).
fn put_a_land_or_a_creature_with_six_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let enchantments = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Enchantment)).count();
    if enchantments >= 6 {
        hand::may_put_onto_battlefield_tapped(g, player, item.object, |g, c| {
            g.chars(c).is(CardType::Creature) || g.chars(c).is(CardType::Land)
        })?;
        return Ok(());
    }
    effects::may_put_a_land_from_hand_tapped(g, item)
}

pub static CARD: CardDef = CardDef {
    // Constellation is an ability word (CR 207.2c); the trigger is CR 603.6a.
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        put_a_land_or_a_creature_with_six_enchantments,
        "Constellation — Whenever an enchantment you control enters, you may put a land card from your hand onto the battlefield tapped. If you control six or more enchantments, instead you may put a creature or land card from your hand onto the battlefield tapped.",
    )],
    ..oracle::COMPOSER_OF_SPRING
};
