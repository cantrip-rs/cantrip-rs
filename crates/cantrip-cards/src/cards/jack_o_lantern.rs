use cantrip_api::*;
use cantrip_mechanics::{effects::exile_first_target_then_draw_a_card, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(TAP).and(SACRIFICE_THIS), exile_first_target_then_draw_a_card, "{1}, {T}, Sacrifice this artifact: Exile up to one target card from a graveyard. Draw a card.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD.optional()]),
        mana_ability(cost("{1}").and(EXILE_THIS), add_any_color(1), "{1}, Exile this card from your graveyard: Add one mana of any color.").from(ZoneKind::Graveyard),
    ],
    ..oracle::JACK_O_LANTERN
};
