use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "{T}: Add {G} or {U}." "Whenever you cast a kicked spell, you gain 2 life." (CR 702.33d, 603.2)
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue]), "{T}: Add {G} or {U}."),
        triggered(when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_kicked_spell), effects::gain_life_amount::<2>, "Whenever you cast a kicked spell, you gain 2 life."),
    ],
    ..oracle::LULLMAGES_FAMILIAR
};
