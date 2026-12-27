use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever equipped creature deals combat damage to a player, scry 1, then draw a card." (CR 510.2, 603.2c): each combat
/// damage event from the equipped creature to a player triggers once; the scry is done in full, then the card is drawn
/// (`effects::scry_then_draw`).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::scry_then_draw::<1>,
            "Whenever equipped creature deals combat damage to a player, scry 1, then draw a card.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::GOGGLES_OF_NIGHT
};
