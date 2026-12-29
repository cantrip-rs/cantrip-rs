use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        // "Each player discards a card" (CR 101.4, 701.9a), in turn order from the active player; sorcery speed (CR 602.5d).
        ability(
            cost("{1}{B}{R}").and(TAP),
            effects::each_player_discards_a_card,
            "{1}{B}{R}, {T}: Each player discards a card. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::RIX_MAADI_DUNGEON_PALACE
};
