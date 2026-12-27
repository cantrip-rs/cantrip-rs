use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This artifact enters tapped." (CR 614.1d) is the shared enters_tapped. "When this artifact enters, you get {E}{E}{E}" (CR 603.6a,
/// 107.14). "{T}: Add {C}." (CR 605.1a) costs nothing else; "{T}, Pay {E}: Add one mana of any color." takes one counter as a cost
/// (CR 602.2), so it is refused with no counter left.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<3>, "When this artifact enters, you get {E}{E}{E} (three energy counters)."),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP.and(Cost::pay_energy(1)), add_any_color(1), "{T}, Pay {E}: Add one mana of any color."),
    ],
    ..oracle::SOLAR_TRANSFORMER
};
