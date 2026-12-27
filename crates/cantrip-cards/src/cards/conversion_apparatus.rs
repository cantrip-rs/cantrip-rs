use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{3}").and(TAP), effects::you_get_energy::<3>, "{3}, {T}: You get {E}{E}{E} (three energy counters)."),
        mana_ability(
            TAP.and(Cost::pay_energy(3)),
            add_by(|g, asker, _| mana::add_in_any_combination(g, asker, ColorSet(0b11111), 3)).yields_any(3),
            "{T}, Pay {E}{E}{E}: Add three mana in any combination of colors.",
        ),
    ],
    ..oracle::CONVERSION_APPARATUS
};
