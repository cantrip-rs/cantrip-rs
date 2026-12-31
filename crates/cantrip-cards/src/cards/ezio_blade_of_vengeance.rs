use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Draw a card."
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

/// "Whenever an Assassin you control deals combat damage to a player" (CR 603.2): once for each Assassin and each player it
/// damaged. Deathtouch is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Assassin) }>),
        draw_a_card,
        "Whenever an Assassin you control deals combat damage to a player, draw a card.",
    )],
    ..oracle::EZIO_BLADE_OF_VENGEANCE
};
