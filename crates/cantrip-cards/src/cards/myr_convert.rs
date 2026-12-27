use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}, Pay 2 life: Add one mana of any color." (CR 605.1a, 119.4). Toxic 1 is in the content.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP.and(life(2)), add_any_color(1), "{T}, Pay 2 life: Add one mana of any color.")],
    ..oracle::MYR_CONVERT
};
