use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d) and its {T}: Add {R} (CR 605.1a): the back face, Song-Mad Ruins.
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::R), "{T}: Add {R}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::SONG_MAD_RUINS
};

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn." (CR 613.1b,
/// 611.2a, 702.10): any creature, one its caster already controls too (the card's ruling); nothing if the target is no
/// longer legal (CR 608.2b). Its Auras and Equipment do not come with it (the ruling).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::gain_control_untap_haste_until_end_of_turn),
    back: Some(&BACK),
    ..oracle::SONG_MAD_TREACHERY
};
