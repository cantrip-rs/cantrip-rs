use cantrip_api::*;
use cantrip_mechanics::the_ring;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, the_ring::the_ring_tempts_you, "When this artifact enters, the Ring tempts you."),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::INHERITED_ENVELOPE
};
