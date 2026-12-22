use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target Rebel card in your graveyard" (CR 115.1): a card in your graveyard with the Rebel subtype, of any card type.
fn rebel_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Rebel])
}

const REBEL_CARD_IN_YOUR_GRAVEYARD: TargetSpec = target(rebel_card_in_your_graveyard);

pub static CARD: CardDef = CardDef {
    abilities: &[
        // X is the value paid (CR 107.3), the search's mana value limit.
        ability(cost("{X}").and(TAP), |g, item| library::search_for_a_subtype_permanent_with_mana_value_at_most(g, item, Subtype::Rebel, item.x as u32),
            "{X}, {T}: Search your library for a Rebel permanent card with mana value X or less, put it onto the battlefield, then shuffle."),
        ability(cost("{3}"), library::put_first_target_on_the_bottom,
            "{3}: Put target Rebel card from your graveyard on the bottom of your library.")
            .targets(&[REBEL_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::LIN_SIVVI_DEFIANT_HERO
};
