use cantrip_api::*;
use cantrip_mechanics::{crew::crew, delayed, effects, exile_this_then_return_it_transformed, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}, {T}"), effects::loot, "{2}, {T}: Draw a card, then discard a card."),
        ability(cost("{4}, {T}"), effects::draw_a_card, "{4}, {T}: Draw a card."),
        ability(cost("{6}, {T}"), effects::return_first_target_to_hand, "{6}, {T}: Return target card from your graveyard to your hand.")
            .targets(&[targets::CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::CONQUERORS_FOOTHOLD
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            delayed::at_end_of_combat_about_this,
            "When this Vehicle attacks, exile it at end of combat, then return it to the battlefield transformed under your control.",
        ),
        crew(4, "Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    delayed: &[delayed_trigger(
        exile_this_then_return_it_transformed,
        "Exile it at end of combat, then return it to the battlefield transformed under your control.",
    )],
    back: Some(&BACK),
    ..oracle::CONQUERORS_GALLEON
};
