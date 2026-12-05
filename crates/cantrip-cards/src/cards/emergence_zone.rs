use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." is a mana ability (CR 605.1a). "{1}, {T}, Sacrifice this land: You may cast spells this turn as though they
/// had flash." is not one (no mana is added): it uses the stack, and as it resolves its controller gets the permission for the rest
/// of the turn (`effects::cast_spells_as_though_flash_this_turn`, CR 702.8a, 611.2c) - a rule about the player, which outlives the
/// land sacrificed to pay for it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}").and(TAP).and(SACRIFICE_THIS),
            effects::cast_spells_as_though_flash_this_turn,
            "{1}, {T}, Sacrifice this land: You may cast spells this turn as though they had flash.",
        ),
    ],
    ..oracle::EMERGENCE_ZONE
};
