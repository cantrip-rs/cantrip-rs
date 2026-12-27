use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this land enters, you get {E}" (CR 603.6a, 107.14). A land with no basic land type has no intrinsic mana ability, so
/// both of its mana abilities are printed here: "{T}: Add {C}." and "{T}, Pay {E}: Add one mana of any color." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<1>, "When this land enters, you get {E} (an energy counter)."),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP.and(Cost::pay_energy(1)), add_any_color(1), "{T}, Pay {E}: Add one mana of any color."),
    ],
    ..oracle::AETHER_HUB
};
