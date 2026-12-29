use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Stonework Packbeast is also a Cleric, Rogue, Warrior, and Wizard." (CR 604.3, 613.1d): a characteristic-defining
/// ability, so it is all of them in every zone, and stays a Beast.
fn also_a_cleric_rogue_warrior_and_wizard(view: &dyn LayerQuery, me: ObjectId, chars: &mut Chars) {
    statics::also_a::<{ lands::sub(Subtype::Cleric) }>(view, me, chars);
    statics::also_a::<{ lands::sub(Subtype::Rogue) }>(view, me, chars);
    statics::also_a::<{ lands::sub(Subtype::Warrior) }>(view, me, chars);
    statics::also_a::<{ lands::sub(Subtype::Wizard) }>(view, me, chars);
}

pub static CARD: CardDef = CardDef {
    // "{2}: Add one mana of any color." A mana ability (CR 605.1a).
    abilities: &[mana_ability(cost("{2}"), add_any_color(1), "{2}: Add one mana of any color.")],
    statics: &[characteristic_defining(Layer::Type, also_a_cleric_rogue_warrior_and_wizard, "Stonework Packbeast is also a Cleric, Rogue, Warrior, and Wizard.")],
    ..oracle::STONEWORK_PACKBEAST
};
