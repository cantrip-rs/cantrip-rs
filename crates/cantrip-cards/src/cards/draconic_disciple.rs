use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{7}").and(TAP).and(SACRIFICE_THIS), tokens::create_a_dragon_5_5, "{7}, {T}, Sacrifice this creature: Create a 5/5 red Dragon creature token with flying."),
    ],
    ..oracle::DRACONIC_DISCIPLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_5_5];
