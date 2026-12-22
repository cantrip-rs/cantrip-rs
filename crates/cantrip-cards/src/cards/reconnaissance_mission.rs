use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever a creature you control deals combat damage to a player" (CR 510.2, 603.2): one trigger for each creature.
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            effects::may_draw_a_card,
            "Whenever a creature you control deals combat damage to a player, you may draw a card.",
        ),
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::RECONNAISSANCE_MISSION
};
