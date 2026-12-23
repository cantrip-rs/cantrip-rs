use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{hand, lands};
use cantrip_oracle as oracle;

/// "You may put a land card from your hand onto the battlefield tapped. If you do, draw a card and repeat this process"
/// (CR 608.2c, 608.2d): each land put is one pass, and the loop ends at the first decline or when no land is left in hand.
/// A land put onto the battlefield is not played (CR 305.2), so it uses no land play.
fn put_a_land_tapped_draw_and_repeat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    while hand::may_put_onto_battlefield_tapped(g, item.controller, item.object, |g, c| g.chars(c).is(CardType::Land))?.is_some() {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        put_a_land_tapped_draw_and_repeat,
        "When this creature enters, you may put a land card from your hand onto the battlefield tapped. If you do, draw a card and repeat this process.",
    )],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_lands_you_control,
        "Cultivator Colossus's power and toughness are each equal to the number of lands you control.",
    )
    .lost_pt(0, 0)],
    ..oracle::CULTIVATOR_COLOSSUS
};
