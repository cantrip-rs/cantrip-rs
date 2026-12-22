use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{B}, Pay 1 life: Add one mana of any color." A mana ability (CR 605.1a) whose cost includes paying 1 life (CR 119.4).
    abilities: &[mana_ability(cost("{B}").and(life(1)), add_any_color(1), "{B}, Pay 1 life: Add one mana of any color.")],
    ..oracle::BLOOD_CELEBRANT
};
