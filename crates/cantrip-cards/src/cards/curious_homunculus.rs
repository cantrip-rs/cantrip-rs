use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "If there are three or more instant and/or sorcery cards in your graveyard" (CR 603.4).
fn three_instant_or_sorcery_cards_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    q.graveyard_of(asker.controller).into_iter().filter(|&card| q.chars(card).is(CardType::Instant) || q.chars(card).is(CardType::Sorcery)).count() >= 3
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggers::PROWESS],
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    ..oracle::VORACIOUS_READER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add(Mana::C).only_for(ManaRestriction::INSTANT_OR_SORCERY_SPELLS),
            "{T}: Add {C}. Spend this mana only to cast an instant or sorcery spell.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::transform_self,
            "At the beginning of your upkeep, if there are three or more instant and/or sorcery cards in your graveyard, transform this creature.",
        )
        .condition(three_instant_or_sorcery_cards_in_your_graveyard),
    ],
    back: Some(&BACK),
    ..oracle::CURIOUS_HOMUNCULUS
};
