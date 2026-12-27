use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you get {E}{E}" (CR 603.6a, 107.14) and "{T}, Pay {E}: Add one mana of any color." (CR 605.1a),
/// a mana ability whose cost is the tap and one energy counter.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        mana_ability(TAP.and(Cost::pay_energy(1)), add_any_color(1), "{T}, Pay {E}: Add one mana of any color."),
    ],
    ..oracle::SERVANT_OF_THE_CONDUIT
};
