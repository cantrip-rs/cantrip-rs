use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." is a mana ability (CR 605.1a). "{G}{U}, {T}: You may cast spells this turn as though they had flash." is not one
/// (no mana is added): it uses the stack, and as it resolves its controller gets the permission for the rest of the turn
/// (`effects::cast_spells_as_though_flash_this_turn`, CR 702.8a, 611.2c). Unlike Emergence Zone's, its cost does not sacrifice the land.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{G}{U}").and(TAP),
            effects::cast_spells_as_though_flash_this_turn,
            "{G}{U}, {T}: You may cast spells this turn as though they had flash.",
        ),
    ],
    ..oracle::ALCHEMISTS_REFUGE
};
