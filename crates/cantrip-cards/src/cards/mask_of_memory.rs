use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

static DRAW_TWO: Question = Question::new("Draw", "draw two cards, then discard a card?", "", "Draw two", "Don't draw");

/// "You may draw two cards. If you do, discard a card." (CR 603.5, 121.3, 608.2c): the Equipment's ability, so "you" is its
/// controller, whoever controls the creature (CR 301.5d). Discarding only follows a yes (CR 118.12).
fn may_draw_two_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_draw(g, item.controller, item.object, 2, &DRAW_TWO)? {
        return Ok(());
    }
    g.end_sentence();
    effects::discard_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_draw_two_then_discard,
            "Whenever equipped creature deals combat damage to a player, you may draw two cards. If you do, discard a card.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::MASK_OF_MEMORY
};
