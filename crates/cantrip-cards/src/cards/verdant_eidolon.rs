use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{G}, Sacrifice this creature: Add three mana of any one color." (CR 605.1a, 602.2)
        mana_ability(cost("{G}").and(SACRIFICE_THIS), add_any_color(3), "{G}, Sacrifice this creature: Add three mana of any one color."),
        // "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand." (CR 113.6k)
        triggered(
            triggers::MULTICOLORED_SPELL_YOU_CAST,
            effects::may_return_this_card_to_hand,
            "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::VERDANT_EIDOLON
};
