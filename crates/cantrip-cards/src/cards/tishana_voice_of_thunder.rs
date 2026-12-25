use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{creatures_you_control, effects, statics};
use cantrip_oracle as oracle;

/// "When Tishana enters, draw a card for each creature you control" (CR 121.1, 608.2h): counted as this resolves, Tishana among
/// them if still there.
fn draw_a_card_for_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_you_control(g, item.controller) as u32;
    effects::draw(g, item, creatures)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        draw_a_card_for_each_creature_you_control,
        "When Tishana enters, draw a card for each creature you control.",
    )],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_cards_in_your_hand,
        "Tishana's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0)],
    play_rules: &[PlayRule::MaximumHandSize(None)],
    ..oracle::TISHANA_VOICE_OF_THUNDER
};
