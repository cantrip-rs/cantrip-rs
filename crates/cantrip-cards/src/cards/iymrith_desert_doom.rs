use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_while_untapped};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Draw a card. Then if you have fewer than three cards in hand, draw cards equal to the difference." (CR 121.1, 121.2,
/// 608.2c, 608.2h): the hand is counted after the first draw, and the difference is drawn as a second instruction.
fn draw_then_up_to_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.end_sentence();
    effects::draw_up_to_cards_in_hand::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        draw_then_up_to_three,
        "Whenever Iymrith deals combat damage to a player, draw a card. Then if you have fewer than three cards in hand, draw cards equal to the difference.",
    )],
    // "Iymrith has ward {4} as long as it's untapped" (CR 702.21a, 604.1): the ward ability is there only while it is untapped,
    // so it judges the targeting as it happens (the ruling).
    delayed: &[triggers::ward::<4>("Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)")],
    statics: &[static_ability(Layer::Ability, itself_while_untapped, grant_delayed_ability, "Iymrith has ward {4} as long as it's untapped.")],
    ..oracle::IYMRITH_DESERT_DOOM
};
