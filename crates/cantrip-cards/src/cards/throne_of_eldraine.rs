use cantrip_api::*;
use cantrip_mechanics::lands::chosen_color;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::aura_enters_choosing_a_color),
    abilities: &[
        mana_ability(
            TAP,
            add_any_color(4).only_for(ManaRestriction::MONOCOLORED_SPELLS_OF_THE_CHOSEN_COLOR),
            "{T}: Add four mana of the chosen color. Spend this mana only to cast monocolored spells of that color.",
        )
        .colors_from(chosen_color),
        ability(cost("{3}").and(TAP), |g, item| effects::draw(g, item, 2), "{3}, {T}: Draw two cards. Spend only mana of the chosen color to activate this ability.").spend_only(chosen_color),
    ],
    ..oracle::THRONE_OF_ELDRAINE
};
