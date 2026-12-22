use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_one_of(&[Color::Green, Color::White]).by(mana::add_chosen_and_doesnt_untap_next_untap_step), "{T}: Add {G} or {W}. This land doesn't untap during your next untap step."),
    ],
    ..oracle::TRANQUIL_GARDEN
};
