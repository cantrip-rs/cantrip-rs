use cantrip_api::*;
use cantrip_mechanics::crew::{crew, vehicles_you_control_become_artifact_creatures};
use cantrip_mechanics::triggers::{subtype_you_control_deal_combat_damage_to_player, THIS_ENTERS};
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Vehicles you control become artifact creatures until end of turn." (CR 611.2c)
fn vehicles_become_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    vehicles_you_control_become_artifact_creatures(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, vehicles_become_creatures, "When The Thanos-Copter enters, Vehicles you control become artifact creatures until end of turn."),
        // One draw for each Vehicle and each player it dealt combat damage to (CR 510.2, 603.2), The Thanos-Copter included.
        triggered(
            when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Vehicle) }>),
            |g, item| effects::draw(g, item, 1),
            "Whenever a Vehicle you control deals combat damage to a player, draw a card.",
        ),
        crew(2, "Crew 2"),
    ],
    ..oracle::THE_THANOS_COPTER
};
