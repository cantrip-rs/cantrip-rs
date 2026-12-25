use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, choose, effects, evoke, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

/// "Choose an opponent. If that player has more cards in hand than you, draw cards equal to the difference." The opponent is chosen
/// without targeting (CR 115.10a, 608.2d) and both hands are counted, all as the ability resolves (CR 608.2h). "You" is the player who
/// controlled the creature as it left (CR 603.3a, 603.10a).
fn draw_the_difference(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents = g.state().opponents(you).collect();
    let Some(opponent) = choose::player(g, you, item.object, opponents, "is the chosen player", 0)? else { return Ok(()) };
    let more = cards_in_hand(g, opponent).saturating_sub(cards_in_hand(g, you));
    effects::draw(g, item, more as u32)
}

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{3}{U}")), "Evoke {3}{U}")],
    abilities: &[
        evoke::sacrifice_trigger("When Slithermuse enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_LEAVES, draw_the_difference, "When this creature leaves the battlefield, choose an opponent. If that player has more cards in hand than you, draw cards equal to the difference."),
    ],
    ..oracle::SLITHERMUSE
};
