use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            |g, item| effects::surveil(g, item, 1),
            "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, surveil 1.",
        )
        .condition(history::you_cast_a_noncreature_spell_this_turn),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}").and(TAP), add_any_color(1), "{1}, {T}: Add one mana of any color."),
    ],
    ..oracle::H_E_R_B_I_E_LOVABLE_ROBOT
};
