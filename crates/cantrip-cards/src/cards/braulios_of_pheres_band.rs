use cantrip_api::*;
use cantrip_mechanics::{hand, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever Braulios attacks, draw a card, then you may put a land card from your hand onto the battlefield." The
/// land is chosen from the hand the draw left (CR 608.2c). The land is put, not played, so it is no
/// land play (CR 305.2), and it enters untapped as nothing says otherwise.
fn draw_then_may_put_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 1);
    hand::may_put_onto_battlefield(g, you, item.object, |c: &Chars| c.is(CardType::Land))?;
    Ok(())
}

/// "Braulios's power and toughness are each equal to the number of lands you control" (CR 604.3, layer 7a): a
/// characteristic-defining ability, so it works in every zone, counting its controller's lands.
pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_lands_you_control,
        "Braulios's power and toughness are each equal to the number of lands you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        draw_then_may_put_a_land,
        "Whenever Braulios attacks, draw a card, then you may put a land card from your hand onto the battlefield.",
    )],
    ..oracle::BRAULIOS_OF_PHERES_BAND
};
