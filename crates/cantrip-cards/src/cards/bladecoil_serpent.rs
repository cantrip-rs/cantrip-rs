use cantrip_api::*;
use cantrip_mechanics::{each_discards_cards, effects::{self, gain_until_end_of_turn}, pump, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "For each {U}{U} spent to cast it" (CR 601.2h): each two mana of the color spent on any part of its cost, none for a
/// creature that wasn't cast.
fn pairs_spent(g: &dyn Game, item: &StackItem, color: Mana) -> u32 {
    g.obj(item.object).spent.get(color) / 2
}

fn draw_for_each_pair_of_blue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let pairs = pairs_spent(g, item, Mana::U);
    effects::draw(g, item, pairs)
}

/// "Each opponent discards a card" that many times over (CR 101.4, 701.9), chosen together.
fn opponents_discard_for_each_pair_of_black(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let pairs = pairs_spent(g, item, Mana::B);
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    each_discards_cards(g, &opponents, item.object, pairs)?;
    Ok(())
}

/// "For each {R}{R} spent to cast it, it gets +1/+0 and gains trample and haste until end of turn" (CR 611.2a): neither ability
/// without a pair.
fn pump_for_each_pair_of_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let pairs = pairs_spent(g, item, Mana::R);
    if pairs == 0 {
        return Ok(());
    }
    g.one_instruction(&mut |g| {
        pump(g, item.object, item.object, pairs as i32, 0);
        for keyword in [Keyword::Trample, Keyword::Haste] {
            gain_until_end_of_turn(g, item.object, item.object, keyword);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            draw_for_each_pair_of_blue,
            "When this creature enters, for each {U}{U} spent to cast it, draw a card.",
        ),
        triggered(
            THIS_ENTERS,
            opponents_discard_for_each_pair_of_black,
            "When this creature enters, for each {B}{B} spent to cast it, each opponent discards a card.",
        ),
        triggered(
            THIS_ENTERS,
            pump_for_each_pair_of_red,
            "When this creature enters, for each {R}{R} spent to cast it, it gets +1/+0 and gains trample and haste until end of turn.",
        ),
    ],
    ..oracle::BLADECOIL_SERPENT
};
