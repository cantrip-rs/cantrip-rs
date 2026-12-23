use cantrip_api::*;
use cantrip_mechanics::{effects, mana, untapped_legendary_creature_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_n(Mana::C, 1), "{T}: Add {C}."),
        ability(cost("{4}").and(TAP).and(Cost::tap_untapped(1, untapped_legendary_creature_you_control)), effects::venture_into_the_dungeon, "{4}, {T}, Tap an untapped legendary creature you control: Venture into the dungeon. Activate only as a sorcery.").sorcery_speed(),
    ],
    ..oracle::DUNGEON_DESCENT
};
