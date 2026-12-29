use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            |g, item| effects::surveil(g, item, 1),
            "At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)",
        ),
        mana_ability(
            exile_from_graveyard(1),
            add(Mana::C).only_for(ManaRestriction::ColoredSpellsWithoutX),
            "Exile a card from your graveyard: Add {C}. Spend this mana only to cast a spell that's one or more colors without {X} in its mana cost.",
        ),
    ],
    ..oracle::TITANS_NEST
};
